"""Side measures of the chord survey: chromatic tones, pedals, and how often each chord is read.

usage: uv run tools/chord_survey/context.py WORK_DIR

It prints, over `tune`:
- the frames of chord error with no acceptable reading (see `survey.py`) and another root,
  where one reading is an applied chord
  and the other a diatonic one, by whether a tone of the applied chord outside the key's scale
  sounds, with the most frequent pairs of labels (the expert's, then the one ranked first);
- the frames over a pedal, and the share of them with a chord error. A label is over a pedal when
  its lowest note is also the lowest note of a neighbouring label with another root, the two
  last two quarter notes or more together, and the note is outside one of the two chords;
- how long the experts and the reading ranked first read each chord quality and each Roman numeral.
"""

import collections
import sys

import survey

MAJOR = (0, 2, 4, 5, 7, 9, 11)
MINOR = (0, 2, 3, 5, 7, 8, 9, 10, 11)


def scale(key):
    """Returns the pitch classes of a key's scale; a minor key has both forms of its sixth and seventh."""
    return {(survey.pitch_class(key) + step) % 12 for step in (MAJOR if key[0].isupper() else MINOR)}


def applied_class(piece, label, segment):
    """Names a frame where one reading is applied and the other diatonic, or None."""
    expert, engine = label["reading"], segment["reading"]
    if ("/" in expert["figure"]) == ("/" in engine["figure"]):
        return None
    if "/" in expert["figure"]:
        shared = max(label["start"], segment["start"]), min(label["end"], segment["end"])
        own = set(survey.members(expert)) - scale(expert["key"]) - set(survey.members(engine))
        sounds = own & piece.notes.classes(*shared)
        return f"expert applied, harmo diatonic: {'a' if sounds else 'no'} chromatic tone of the chord sounds"
    own = set(survey.members(engine)) - scale(engine["key"])
    sounds = own & piece.notes.classes(segment["start"], segment["end"])
    return f"harmo applied, expert diatonic: {'a' if sounds else 'no'} chromatic tone of the chord sounds"


def is_over_pedal(piece, labels, index):
    label = labels[index]
    lowest = piece.notes.lowest(label["start"], label["end"])
    tones = survey.members(label["reading"])
    for other in labels[max(index - 1, 0) : index] + labels[index + 1 : index + 2]:
        other_tones = survey.members(other["reading"])
        together = max(label["end"], other["end"]) - min(label["start"], other["start"])
        if lowest is None or not tones or not other_tones or together < 2.0:
            continue
        held = piece.notes.lowest(other["start"], other["end"]) == lowest
        outside = lowest % 12 not in tones or lowest % 12 not in other_tones
        if held and outside and other["reading"]["root"] != label["reading"]["root"]:
            return True
    return False


def main():
    total = 0
    applied, pairs, pedal = (
        collections.Counter(),
        collections.defaultdict(collections.Counter),
        collections.Counter(),
    )
    read = {
        name: collections.Counter()
        for name in ("expert quality", "harmo quality", "expert numeral", "harmo numeral")
    }
    for piece in survey.pieces(sys.argv[1]):
        total += piece.frames()
        errors = set()
        for time, label, segment, how, acceptable in piece.chord_errors():
            if acceptable:
                continue
            errors.add(round(time / survey.STEP))
            both = survey.members(label["reading"]) and survey.members(segment["reading"])
            name = both and how.startswith("root") and applied_class(piece, label, segment)
            if name:
                applied[name] += 1
                figures = (label["reading"]["figure"], segment["reading"]["figure"])
                pairs[name][" > ".join(survey.numeral(figure) for figure in figures)] += 1
        labels = piece.labels.spans
        for index, label in enumerate(labels):
            frames = range(round(label["start"] / survey.STEP), round(label["end"] / survey.STEP))
            if is_over_pedal(piece, labels, index):
                pedal["frames"] += len(frames)
                pedal["errors"] += sum(frame in errors for frame in frames)
            pedal["all errors"] += sum(frame in errors for frame in frames)
            length = label["end"] - label["start"]
            read["expert quality"][label["reading"]["quality"]] += length
            read["expert numeral"][survey.numeral(label["reading"]["figure"].split("/")[0])] += length
        for segment in piece.segments.spans:
            if piece.labels.at(segment["start"]) or piece.labels.at(segment["end"] - survey.STEP):
                length = segment["end"] - segment["start"]
                read["harmo quality"][segment["reading"]["quality"]] += length
                read["harmo numeral"][survey.numeral(segment["reading"]["figure"].split("/")[0])] += length
    print("applied against diatonic, with another root")
    for name, frames in applied.most_common():
        print(f"{frames:8d} {100 * frames / total:5.2f}%  {name}")
        print("        " + ", ".join(f"{pair} {count}" for pair, count in pairs[name].most_common(8)))
    share = 100 * pedal["frames"] / total
    rate, overall = 100 * pedal["errors"] / pedal["frames"], 100 * pedal["all errors"] / total
    print(f"\nover a pedal: {pedal['frames']} frames ({share:.2f}%), {pedal['errors']} with a chord error")
    print(f"  ({rate:.1f}% of them, against {overall:.1f}% of all frames)")
    for what in ("quality", "numeral"):
        print(f"\n{what}: quarter notes read by the experts, by harmo, and the ratio")
        for name, length in read[f"expert {what}"].most_common(24):
            mine = read[f"harmo {what}"][name]
            print(f"  {name:8s} {length:8.0f} {mine:8.0f} {mine / length:5.2f}")


main()
