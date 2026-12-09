"""Sorts the frames of chord error with no acceptable reading by what sounds under them.

usage: uv run tools/chord_survey/patterns.py WORK_DIR

It prints three tables, each as frames and as a share of the labelled frames of `tune`:
- the frames by kind of difference and by collection;
- the frames by how the notes under the expert's label fit the two chords. "Under the label" is
  the stretch that the expert's label and the span ranked first share;
- the frames where no tone that separates the chord ranked first from the expert's sounds under the label,
  by where in the span ranked first such a tone does sound.
A frame has no acceptable reading when the reading ranked first is unexplained and no acceptable reading
is offered there (see `survey.py`).
"""

import collections
import sys

import survey


def inversion_class(piece, label, segment, shared):
    lowest = piece.notes.lowest(*shared) % 12
    if lowest == survey.bass_of(label["reading"]):
        return "inversion: the lowest note under the label is the expert's bass"
    if lowest == survey.bass_of(segment["reading"]):
        return "inversion: the lowest note under the label is the bass ranked first"
    return "inversion: the lowest note under the label is neither bass"


def seventh_class(how, expert, engine, sounding):
    if how == "seventh added":
        return f"seventh added: it {'sounds' if engine[3] in sounding else 'does not sound'} under the label"
    return f"seventh missing: it {'sounds' if expert[3] in sounding else 'does not sound'} under the label"


def is_dominant_pair(label, segment):
    """Reports whether the two readings are V and vii of the same degree."""
    names = [
        survey.numeral(span["reading"]["figure"]).replace("ø", "").replace("o", "")
        for span in (label, segment)
    ]
    heads, tails = zip(*(name.partition("/")[::2] for name in names))
    return tails[0] == tails[1] and {head.upper() for head in heads} == {"V", "VII"}


def root_class(label, segment, expert, engine, sounding):
    if is_dominant_pair(label, segment):
        return "root: V against vii of the same degree"
    outside_expert, outside_engine = sounding - set(expert), sounding - set(engine)
    if not outside_expert and not outside_engine:
        return "root: every note fits both chords"
    if not outside_expert:
        return "root: every note fits the expert's chord and not the one ranked first"
    if not outside_engine:
        return "root: every note fits the chord ranked first and not the expert's"
    longer = segment["end"] - segment["start"] > label["end"] - label["start"] + 1e-6
    return f"root: neither chord holds every note; the span ranked first is {'longer' if longer else 'as short or shorter'}"


def note_class(piece, label, segment, how):
    """Names how the notes under the expert's label fit the two chords."""
    expert, engine = survey.members(label["reading"]), survey.members(segment["reading"])
    if not expert or not engine:
        return "an augmented sixth or a chord outside the templates"
    shared = max(label["start"], segment["start"]), min(label["end"], segment["end"])
    sounding = piece.notes.classes(*shared)
    if len(sounding) <= 1:
        return "one pitch class sounds"
    if how == "inversion":
        return inversion_class(piece, label, segment, shared)
    if how.startswith("seventh"):
        return seventh_class(how, expert, engine, sounding)
    return root_class(label, segment, expert, engine, sounding)


def pooled_class(piece, label, segment, how):
    """Names where the tones that only the chord ranked first has sound, when none sounds under the label."""
    expert, engine = survey.members(label["reading"]), survey.members(segment["reading"])
    if how == "inversion" or not expert or not engine:
        return None
    start, end = max(label["start"], segment["start"]), min(label["end"], segment["end"])
    sounding = piece.notes.classes(start, end)
    own = [tone for tone in engine if tone not in expert]
    if len(sounding) < 2 or not own or any(tone in sounding for tone in own):
        return None
    earlier = piece.notes.classes(segment["start"], start) if segment["start"] < start else set()
    later = piece.notes.classes(end, segment["end"]) if segment["end"] > end else set()
    before, after = any(tone in earlier for tone in own), any(tone in later for tone in own)
    where = (
        "earlier in the span ranked first"
        if before
        else "only later in the span ranked first"
        if after
        else "nowhere in the span ranked first"
    )
    what = "seventh" if how.startswith("seventh") else "root or quality"
    fits = "holds every note" if not sounding - set(expert) else "has other notes"
    return f"{what}: it sounds {where}; the expert's chord {fits} under the label"


def main():
    total = 0
    kinds, groups, classes, pooled = (collections.Counter() for _ in range(4))
    music = collections.Counter()
    for piece in survey.pieces(sys.argv[1]):
        total += piece.frames()
        music[survey.collection(piece.score)] += piece.frames()
        for _time, label, segment, how, acceptable in piece.chord_errors():
            if acceptable:
                continue
            kinds[how] += 1
            groups[survey.collection(piece.score)] += 1
            classes[note_class(piece, label, segment, how)] += 1
            where = pooled_class(piece, label, segment, how)
            if where:
                pooled[where] += 1
    errors = sum(kinds.values())
    print(
        f"labelled frames {total:.0f}; frames of chord error with no acceptable reading {errors} ({100 * errors / total:.2f}%)"
    )
    print("\nby kind")
    survey.report(kinds, total)
    print("\nby collection, with the share of the collection's own frames")
    for name, frames in groups.most_common():
        print(
            f"{frames:8d} {100 * frames / total:5.2f}%  {name} ({100 * frames / music[name]:.1f}% of its music)"
        )
    print("\nby how the notes under the expert's label fit the two chords")
    survey.report(classes, total)
    print(
        f"\nno tone that only the chord ranked first has sounds under the label: {sum(pooled.values())} frames"
    )
    survey.report(pooled, total)


main()
