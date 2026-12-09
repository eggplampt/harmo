"""Counts chromatic tones that rise a semitone, by whether the expert's chord and harmo's hold them.

usage: uv run tools/chord_survey/leading_tones.py WORK_DIR

A chromatic tone is a note outside the scale of the main analyst's key, at a time when harmo's
first-ranked reading is in the same key. It rises when a note a semitone higher starts within two quarter
notes after it ends, and the higher note is the root or third of the expert's chord sounding then.
Two quarter notes is the lag a rule may wait for, so the rise is heard in time. Each rise is one of
three shapes:
- a lower neighbour, when a note a semitone higher ended as the chromatic tone began;
- passing, when a note a semitone lower ended as it began;
- free, otherwise.

It prints the frames of the chromatic tones by whether each reading holds the tone, split by shape,
by length, by beat, by the degree of the next chord the tone reaches, and by whether harmo's own
next chord is reached too, which is what a rule would see. The two rows that matter are those where
harmo leaves the tone out: where the expert holds it (a rule could fix them) and where the expert
leaves it out too and harmo's chord is the expert's (a rule could break them). Fixes are split by
whether an equivalence already credits harmo's chord or a second analyst disagrees with the first ("credited
or disputed"), since a rule gains nothing under the equivalences there. An augmented sixth has no template, so
it counts as leaving the tone out.
"""

import collections
import sys

import survey

LAG = 2.0
EPSILON = 1e-6
MAJOR = (0, 2, 4, 5, 7, 9, 11)
MINOR = (0, 2, 3, 5, 7, 8, 9, 10, 11)


def scale(key):
    """Returns the pitch classes of a key's scale; a minor key has both forms of its sixth and seventh."""
    return {(survey.pitch_class(key) + step) % 12 for step in (MAJOR if key[0].isupper() else MINOR)}


def rise(piece, note):
    """Returns the onset of the first note a semitone above a note, within the lag after it ends."""
    onset, duration, pitch = note
    end = onset + duration
    later = piece.notes.between(end - EPSILON, end + LAG)
    onsets = [other[0] for other in later if other[2] == pitch + 1 and other[0] >= end - EPSILON]
    return min(onsets, default=None)


def shape(piece, note):
    """Names how a chromatic tone was approached: from a semitone above, below, or otherwise."""
    onset, _, pitch = note
    before = piece.notes.between(onset - 0.01, onset + 0.01)
    ended = {other[2] for other in before if abs(other[0] + other[1] - onset) < 0.01}
    if pitch + 1 in ended:
        return "lower neighbour"
    return "passing" if pitch - 1 in ended else "free"


def target(reading, pitch_class):
    """Names the member a pitch class is in a reading's chord: root, third, or None."""
    tones = survey.members(reading)
    if not tones or pitch_class not in tones[:2]:
        return None
    return "root" if tones[0] == pitch_class else "third"


def length(duration):
    return "under an eighth" if duration < 0.5 else ("eighth" if duration < 1.0 else "quarter or more")


def beat(onset):
    return "on a quarter beat" if abs(onset - round(onset)) < EPSILON else "off the beat"


def same_chord(label, segment):
    keys = ("root", "quality", "inversion")
    return all(label["reading"][k] == segment["reading"][k] for k in keys)


def holds(reading, pitch_class):
    return pitch_class in (survey.members(reading) or ())


def classify(label, segment, pitch_class, errors, time):
    """Names a frame by which readings hold the chromatic tone and whether harmo's chord is right."""
    expert, engine = holds(label["reading"], pitch_class), holds(segment["reading"], pitch_class)
    if engine:
        return "harmo holds it"
    if expert:
        uncredited = round(time / survey.STEP) in errors
        return "FIX: expert holds, harmo leaves out" + ("" if uncredited else " (credited or disputed)")
    if same_chord(label, segment):
        return "RISK: both leave out, harmo right"
    return "both leave out, harmo wrong"


def rises(piece):
    """Yields `(note, shape, expert's target, harmo's target)` for each chromatic tone rising a semitone."""
    for note in piece.notes.notes:
        label, segment = piece.labels.at(note[0]), piece.segments.at(note[0])
        if not label or not segment or label["reading"]["key"] != segment["reading"]["key"]:
            continue
        if note[2] % 12 in scale(label["reading"]["key"]):
            continue
        landing = rise(piece, note)
        next_label = landing is not None and piece.labels.at(landing)
        if not next_label:
            continue
        degree = target(next_label["reading"], (note[2] + 1) % 12)
        next_segment = piece.segments.at(landing)
        heard = next_segment and target(next_segment["reading"], (note[2] + 1) % 12)
        yield note, shape(piece, note), degree, heard


def main():
    tables = collections.defaultdict(collections.Counter)
    total = 0
    for piece in survey.pieces(sys.argv[1]):
        total += piece.frames()
        errors = {round(time / survey.STEP) for time, *_, credited in piece.chord_errors() if not credited}
        seen = set()
        for note, how, degree, heard in rises(piece):
            if degree is None:
                continue
            for index in range(max(1, round(note[1] / survey.STEP))):
                time = note[0] + index * survey.STEP
                frame = round(time / survey.STEP)
                label, segment = piece.labels.at(time), piece.segments.at(time)
                if frame in seen or not label or not segment:
                    continue
                if label["reading"]["key"] != segment["reading"]["key"]:
                    continue
                seen.add(frame)
                row = classify(label, segment, note[2] % 12, errors, time)
                tables["all"][row] += 1
                tables[f"shape: {how}"][row] += 1
                tables[f"length: {length(note[1])}"][row] += 1
                tables[f"beat: {beat(note[0])}"][row] += 1
                tables[f"reaches the expert's next {degree}"][row] += 1
                tables[f"harmo's next chord: {heard or 'not reached'}"][row] += 1
                together = f"{how}, {length(note[1])}, {beat(note[0])}"
                tables["by shape, length and beat together"][f"{together}: {row}"] += 1
    for name in sorted(tables, key=lambda name: (name != "all", name)):
        print(f"\n{name}")
        survey.report(tables[name], total)


if __name__ == "__main__":
    main()
