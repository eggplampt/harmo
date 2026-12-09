"""Reads the notes of a MusicXML score, for printing beside the labels of a place."""

import xml.etree.ElementTree as ET
import zipfile

ACCIDENTALS = {-2: "bb", -1: "b", 0: "", 1: "#", 2: "##"}
SEMITONES = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}


def score_root(path):
    """Returns the root element of a .mxl or .musicxml file."""
    if str(path).endswith(".mxl"):
        archive = zipfile.ZipFile(path)
        names = [name for name in archive.namelist() if not name.startswith("META-INF")]
        return ET.fromstring(archive.read(next(name for name in names if name.endswith(("xml", "musicxml")))))
    return ET.parse(path).getroot()


def measure_notes(measure, divisions):
    """Returns a measure's pitched notes as (offset, name, height, tied, duration) and its length, in
    quarter notes."""
    notes, cursor, chord_start, length = [], 0.0, 0.0, 0.0
    for element in measure:
        if element.tag == "attributes" and element.find("divisions") is not None:
            divisions[0] = int(element.findtext("divisions"))
        elif element.tag in ("backup", "forward"):
            step = int(element.findtext("duration")) / divisions[0]
            cursor += step if element.tag == "forward" else -step
        elif element.tag == "note" and element.find("grace") is None:
            duration = int(element.findtext("duration") or 0) / divisions[0]
            if element.find("chord") is None:
                chord_start, cursor = cursor, cursor + duration
            pitch = element.find("pitch")
            if pitch is not None:
                notes.append((chord_start, *pitch_of(pitch), tied_over(element), duration))
        length = max(length, cursor)
    return notes, length


def pitch_of(pitch):
    """Returns a pitch's name, such as `F#4`, and its height in semitones."""
    step, octave = pitch.findtext("step"), int(pitch.findtext("octave"))
    alter = int(float(pitch.findtext("alter") or 0))
    return f"{step}{ACCIDENTALS.get(alter, '?')}{octave}", 12 * octave + SEMITONES[step] + alter


def tied_over(note):
    return any(tie.get("type") == "stop" for tie in note.findall("tie"))


def notes_by_onset(path):
    """Returns {(onset in quarter notes, measure number): note names from the lowest up, `~` before a tied one}.

    Repeats are not played out, as in the analysis. A measure is as long as its longest part.
    """
    parts = score_root(path).findall("part")
    lengths, placed = [], []
    for part in parts:
        divisions = [1]
        for index, measure in enumerate(part.findall("measure")):
            notes, length = measure_notes(measure, divisions)
            placed += [(index, measure.get("number"), *note) for note in notes]
            lengths += [0.0] * (index + 1 - len(lengths))
            lengths[index] = max(lengths[index], length)
    starts = [sum(lengths[:index]) for index in range(len(lengths))]
    found = {}
    for index, number, offset, name, height, tied, _ in placed:
        found.setdefault((starts[index] + offset, number), []).append((height, ("~" if tied else "") + name))
    return {where: [name for _, name in sorted(notes)] for where, notes in sorted(found.items())}


def sounding_by_onset(path):
    """Returns [(onset, measure number, struck, held)] for every onset in the score, in order: the notes
    struck there and the notes still sounding from before, each from the lowest up. A note tied over from
    before counts as held. Repeats are not played out."""
    parts = score_root(path).findall("part")
    lengths, placed = [], []
    for part in parts:
        divisions = [1]
        for index, measure in enumerate(part.findall("measure")):
            notes, length = measure_notes(measure, divisions)
            placed += [(index, measure.get("number"), *note) for note in notes]
            lengths += [0.0] * (index + 1 - len(lengths))
            lengths[index] = max(lengths[index], length)
    starts = [sum(lengths[:index]) for index in range(len(lengths))]
    notes = [
        (starts[index] + offset, starts[index] + offset + duration, number, name, height, tied)
        for index, number, offset, name, height, tied, duration in placed
    ]
    onsets = sorted({(start, number) for start, _, number, _, _, tied in notes if not tied})
    found = []
    for onset, number in onsets:
        struck = sorted({(h, n) for s, _, _, n, h, tied in notes if s == onset and not tied})
        held = sorted({(h, n) for s, e, _, n, h, tied in notes if (s < onset < e) or (s == onset and tied)})
        found.append((onset, number, [n for _, n in struck], [n for _, n in held]))
    return found
