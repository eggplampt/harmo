"""Sorts the frames with only the inversion wrong by where each bass sounds.

usage: uv run tools/chord_survey/bass.py WORK_DIR

"Under the label" is the stretch that the expert's label and harmo's span share. For each class
it prints the frames that are not written differently and those it credits, and the most frequent
pairs of labels (the expert's, then harmo's). A bass written as a grace note is found in the score
file: harmo does not read grace notes.
"""

import collections
import re
import sys
import zipfile

import survey


def score_text(score):
    path = survey.DATA / score
    if path.suffix != ".mxl":
        return path.read_text(errors="replace")
    with zipfile.ZipFile(path) as archive:
        name = next(name for name in archive.namelist() if name.endswith("xml") and "META" not in name)
        raw = archive.read(name)
    return (
        raw.decode("utf-16")
        if raw[:2] in (b"\xff\xfe", b"\xfe\xff")
        else raw.decode("utf8", errors="replace")
    )


def grace_notes(score):
    """Returns the MIDI pitches of the grace notes of each measure, by measure number."""
    text = score_text(score)
    found = collections.defaultdict(list)
    if "<grace" not in text:
        return found
    for measure in re.finditer(r'<measure[^>]*number="([^"]+)"[^>]*>(.*?)</measure>', text, re.DOTALL):
        for note in re.findall(r"<note.*?</note>", measure.group(2), re.DOTALL):
            pitch = re.search(r"<step>(.)</step>(?:\s*<alter>(-?\d)</alter>)?\s*<octave>(\d)", note)
            if "<grace" in note and pitch:
                step, alter, octave = pitch.groups()
                found[measure.group(1)].append(
                    survey.SEMITONES[step] + int(alter or 0) + 12 * (int(octave) + 1)
                )
    return found


def first_lowest(piece, start, end):
    """Returns the lowest of the notes that sound where a stretch begins."""
    notes = piece.notes.between(start, end)
    first = max(min(note[0] for note in notes), start)
    return min(note[2] for note in notes if note[0] <= first + 1e-6)


def bass_class(piece, graces, label, segment):
    expert, engine = survey.bass_of(label["reading"]), survey.bass_of(segment["reading"])
    start, end = max(label["start"], segment["start"]), min(label["end"], segment["end"])
    lowest = piece.notes.lowest(start, end)
    if expert is None or engine is None or lowest is None:
        return None
    if any(note < lowest and note % 12 == expert for note in graces.get(segment["measure"], [])):
        return "the expert's bass is a grace note below the other notes"
    if lowest % 12 == expert:
        span_lowest = piece.notes.lowest(segment["start"], segment["end"])
        elsewhere = span_lowest % 12 == engine and span_lowest < lowest
        tail = (
            "a lower chord tone sounds elsewhere in harmo's span"
            if elsewhere
            else "harmo names a higher note"
        )
        return f"the expert's bass is the lowest note under the label; {tail}"
    if lowest % 12 != engine:
        return "the lowest note under the label is neither bass"
    if expert not in piece.notes.classes(start, end):
        return "harmo's bass is the lowest note under the label; the expert's does not sound there"
    first = first_lowest(piece, start, end) % 12 == expert
    tail = "is the lowest note struck first" if first else "sounds above it"
    return f"harmo's bass is the lowest note under the label; the expert's {tail}"


def main():
    total = 0
    counts = {False: collections.Counter(), True: collections.Counter()}
    pairs = collections.defaultdict(collections.Counter)
    for piece in survey.pieces(sys.argv[1]):
        total += piece.frames()
        graces = grace_notes(piece.score)
        for _time, label, segment, how, credited in piece.chord_errors():
            name = how == "inversion" and bass_class(piece, graces, label, segment)
            if not name:
                continue
            counts[credited][name] += 1
            if not credited:
                figures = (label["reading"]["figure"], segment["reading"]["figure"])
                pairs[name][" > ".join(figure.split("/")[0] for figure in figures)] += 1
    print("frames not credited | credited by an equivalence, as shares of the labelled frames")
    for name, frames in counts[False].most_common():
        credited = counts[True][name]
        print(
            f"{frames:7d} {100 * frames / total:5.2f}% | {credited:7d} {100 * credited / total:5.2f}%  {name}"
        )
        print("        " + ", ".join(f"{pair} {count}" for pair, count in pairs[name].most_common(6)))


main()
