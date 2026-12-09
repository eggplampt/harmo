"""Counts the tonics harmo reads after their dominant, by whether the notes of the arrival support them.

usage: uv run tools/chord_survey/resolution.py WORK_DIR

An arrival is a span of the reading ranked first at the end with a major or minor triad whose previous span is its
dominant: a major triad or dominant seventh a fifth above, or a diminished triad or seventh a
semitone below. Only arrivals where three or more pitch classes sound and the lowest note is
struck with the span are counted, which leaves out pedals and suspensions in the bass.
Each frame of an arrival is sorted by whether the bass struck there belongs to harmo's chord,
whether the notes sounding at the arrival spell another complete chord, and whether the main
analyst has the same root. It also lists some of the places for the viewer.
"""

import collections
import itertools
import random
import sys

import survey

SPELLED = [
    {(root + step) % 12 for step in template} for root in range(12) for template in survey.TEMPLATES.values()
]


def is_dominant_of(previous, reading):
    above = (survey.pitch_class(previous["root"]) - survey.pitch_class(reading["root"])) % 12
    return (previous["quality"] in ("M", "Mm7") and above == 7) or (
        previous["quality"] in ("d", "dd7", "dm7") and above == 11
    )


def arrival_class(piece, segment):
    """Names what sounds where a span begins, or None where the arrival is not counted."""
    start = segment["start"]
    sounding = piece.notes.between(start, start + 0.01)
    struck = [note for note in sounding if abs(note[0] - start) < 0.01]
    classes = {note[2] % 12 for note in sounding}
    if not struck or len(classes) < 3 or min(note[2] for note in struck) > min(note[2] for note in sounding):
        return None
    tones = set(survey.members(segment["reading"]))
    bass = "in the chord" if min(note[2] for note in sounding) % 12 in tones else "outside the chord"
    other = classes in SPELLED and not classes <= tones
    return f"bass {bass}; the arrival {'spells another complete chord' if other else 'spells no other chord'}"


def main():
    total = 0
    counts = collections.Counter()
    places = []
    for piece in survey.pieces(sys.argv[1]):
        total += piece.frames()
        spans = piece.segments.spans
        for previous, segment in itertools.pairwise(spans):
            reading = segment["reading"]
            if reading["quality"] not in ("M", "m") or not survey.members(previous["reading"]):
                continue
            arrival = is_dominant_of(previous["reading"], reading) and arrival_class(piece, segment)
            if not arrival:
                continue
            for index in range(round((segment["end"] - segment["start"]) / survey.STEP)):
                label = piece.labels.at(segment["start"] + index * survey.STEP)
                if not label:
                    continue
                same = survey.pitch_class(label["reading"]["root"]) == survey.pitch_class(reading["root"])
                counts[f"{arrival}; the expert has {'the same' if same else 'another'} root"] += 1
                if index == 0 and not same and "outside" in arrival:
                    expert = f"{label['reading']['key']}: {label['reading']['figure']}"
                    places.append((piece.id, segment["measure"], segment["start"], expert, reading["figure"]))
    survey.report(counts, total)
    print(
        f"\n{len(places)} arrivals with the bass outside harmo's chord and another root for the expert, such as:"
    )
    for where in random.Random(3).sample(places, 20):
        print("  {} m. {} at {:.2f}: expert {}, harmo {}".format(*where))


main()
