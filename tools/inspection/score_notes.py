"""Reads the notes of a MusicXML score, for printing beside the labels of a place."""

import xml.etree.ElementTree as ET
import zipfile

import measure_numbers

ACCIDENTALS = {-2: "bb", -1: "b", 0: "", 1: "#", 2: "##"}
SEMITONES = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}
EPSILON = 1e-6


def score_root(path):
    """Returns the root element of a .mxl or .musicxml file."""
    if str(path).endswith(".mxl"):
        archive = zipfile.ZipFile(path)
        names = [name for name in archive.namelist() if not name.startswith("META-INF")]
        return ET.fromstring(archive.read(next(name for name in names if name.endswith(("xml", "musicxml")))))
    return ET.parse(path).getroot()


def measure_notes(measure, state):
    """Returns a measure's pitched notes as (offset, name, height, tied, duration) and its length, in
    quarter notes. `state` carries the divisions and the time signature from one measure to the next."""
    notes, cursor, chord_start, reached = [], 0.0, 0.0, 0.0
    for element in measure:
        if element.tag == "attributes":
            read_attributes(element, state)
        elif element.tag in ("backup", "forward"):
            step = int(element.findtext("duration")) / state["divisions"]
            cursor += step if element.tag == "forward" else -step
        elif element.tag == "note" and element.find("grace") is None:
            duration = int(element.findtext("duration") or 0) / state["divisions"]
            if element.find("chord") is None:
                chord_start, cursor = cursor, cursor + duration
            pitch = element.find("pitch")
            if pitch is not None:
                notes.append((chord_start, *pitch_of(pitch), tied_over(element), duration))
        reached = max(reached, cursor)
    return notes, measure_length(measure, reached, state["bar"])


def new_state():
    """Returns the state that `measure_notes` starts a part with."""
    return {"divisions": 1, "bar": 4.0}


def read_attributes(attributes, state):
    if attributes.find("divisions") is not None:
        state["divisions"] = int(attributes.findtext("divisions"))
    time = attributes.find("time")
    if time is not None and time.findtext("beats") and time.findtext("beat-type"):
        beats = sum(int(b) for b in time.findtext("beats").split("+") if b.strip().isdigit())
        state["bar"] = beats * 4 / int(time.findtext("beat-type")) if beats else state["bar"]


def measure_length(measure, reached, bar):
    """Returns how long a measure lasts, as harmo's reader decides it:
    - a measure with nothing in it takes no time;
    - a measure of rests lasts at most a full bar, since some files write a whole-bar rest twice;
    - a measure whose contents take no time, such as one holding only grace notes, lasts a full bar."""
    events = [e for e in measure if e.tag in ("note", "forward")]
    if reached > EPSILON:
        is_rests_only = all(e.tag == "forward" or e.find("rest") is not None for e in events)
        return min(reached, bar) if is_rests_only else reached
    return bar if events else 0.0


def pitch_of(pitch):
    """Returns a pitch's name, such as `F#4`, and its height in semitones."""
    step, octave = pitch.findtext("step"), int(pitch.findtext("octave"))
    alter = int(float(pitch.findtext("alter") or 0))
    return f"{step}{ACCIDENTALS.get(alter, '?')}{octave}", 12 * octave + SEMITONES[step] + alter


def tied_over(note):
    return any(tie.get("type") == "stop" for tie in note.findall("tie"))


def notes_by_onset(path):
    """Returns {(onset in quarter notes, measure number): note names from the lowest up, `~` before a tied one}.

    Repeats are not played out, as in the analysis.
    """
    found = {}
    for start, _, number, name, height, tied in placed_notes(path):
        found.setdefault((start, number), []).append((height, ("~" if tied else "") + name))
    return {where: [name for _, name in sorted(notes)] for where, notes in sorted(found.items())}


def sounding_by_onset(path):
    """Returns [(onset, measure number, struck, held)] for every onset in the score, in order: the notes
    struck there and the notes still sounding from before, each from the lowest up. A note tied over from
    before counts as held. Repeats are not played out."""
    notes = placed_notes(path)
    onsets = sorted({(start, number) for start, _, number, _, _, tied in notes if not tied})
    found = []
    for onset, number in onsets:
        struck = sorted({(h, n) for s, _, _, n, h, tied in notes if s == onset and not tied})
        held = sorted({(h, n) for s, e, _, n, h, tied in notes if (s < onset < e) or (s == onset and tied)})
        found.append((onset, number, [n for _, n in struck], [n for _, n in held]))
    return found


def placed_notes(path):
    """Returns every pitched note as (start, end, measure number, name, height, tied), times in quarter notes.

    As in harmo's reader, a measure is as long as its longest part and takes its number from the first part,
    and a note counts as tied only when the same part has a note of its pitch that ends where it starts.
    """
    lengths, numbers, placed = [], [], []
    for part_index, part in enumerate(score_root(path).findall("part")):
        state = new_state()
        for index, measure in enumerate(part.findall("measure")):
            notes, length = measure_notes(measure, state)
            placed += [(part_index, index, *note) for note in notes]
            if index == len(lengths):
                lengths.append(0.0)
                numbers.append(measure.get("number") or "")
            lengths[index] = max(lengths[index], length)
    starts = [sum(lengths[:index]) for index in range(len(lengths))]
    numbers = measure_numbers.restore_stray_numbers(numbers)
    timed = [
        (part, starts[index] + offset, starts[index] + offset + duration, numbers[index], name, height, tied)
        for part, index, offset, name, height, tied, duration in placed
    ]
    ends = {(part, height, round(end, 6)) for part, _, end, _, _, height, _ in timed}
    return [
        (start, end, number, name, height, tied and (part, height, round(start, 6)) in ends)
        for part, start, end, number, name, height, tied in timed
    ]
