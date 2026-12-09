"""Counts the music that later listening corrects and the music it spoils, on `tune`.

usage: uv run tools/inspection/flows.py WORK_DIR

At each change in the notes it compares two readings with the main analysis: the reading held at
the moment (the best hypothesis two quarter notes later) and the reading ranked first at the end. A label matches when
its key and its figure are the expert's, as `harmo inspect` writes them. Music is weighted by its
length. The music the reading ranked first at the end loses is split by what it has wrong there.
"""

import bisect
import collections
import sys
from concurrent.futures import ThreadPoolExecutor

import corpus

LAG = 2.0


def held_at_the_moment(document):
    """Returns, for each slice, the reading that the best hypothesis LAG quarter notes later gives it."""
    starts = [piece_slice["start"] for piece_slice in document["slices"]]
    held, segments = {}, []
    for index, moment in enumerate(document["moments"]):
        if moment["segments"]:
            first = moment["segments"][0]["start"]
            segments = [segment for segment in segments if segment["start"] < first] + moment["segments"]
        # This beam is the last to begin within LAG of the slices from `earliest` on.
        earliest = bisect.bisect_left(starts, starts[index] - LAG)
        latest = bisect.bisect_left(starts, starts[index + 1] - LAG) if index + 1 < len(starts) else index + 1
        for read in range(earliest, min(latest, index + 1)):
            held[read] = corpus.reading_at(segments, starts[read])
    return held


def kind_of_loss(rows, at, top, held):
    """Names what the reading ranked first at the end has wrong where the reading held at the moment was right."""
    expert_key = rows[at]["expert"]["key"]
    if top is None or top["key"] == expert_key:
        same_chord = top and (top["root"], top["quality"]) == (held["root"], held["quality"])
        return "in the key: only the inversion" if same_chord else "in the key: another chord"
    other = lambda found: next(
        (row["expert"]["key"] for row in found if row["expert"]["key"] != expert_key), None
    )
    following, before = other(rows[at + 1 :]), other(reversed(rows[:at]))
    if top["key"] == following == before:
        return "key: the key on both sides (the excursion is not taken)"
    if top["key"] == following:
        return "key: the next key, taken early"
    return "key: the previous key, kept late" if top["key"] == before else "key: another key"


def flows_of(work, pieces, pid):
    """Returns the lengths of music by (top right, held right), and the lost music by kind."""
    rows = corpus.labelled_rows(work, pid)
    counts, losses = collections.Counter(), collections.Counter()
    if not rows:
        return counts, losses
    document = corpus.analysis(pid, pieces)
    held = held_at_the_moment(document)
    times = [row["time"] for row in rows]
    for index, piece_slice in enumerate(document["slices"]):
        at = bisect.bisect_right(times, piece_slice["start"] + 1e-9) - 1
        if at < 0:
            continue
        expert = corpus.label(rows[at]["expert"])
        top = corpus.reading_at(document["segments"], piece_slice["start"])
        length = piece_slice["end"] - piece_slice["start"]
        right = (corpus.label(top) == expert, corpus.label(held.get(index)) == expert)
        counts[right] += length
        if right == (False, True):
            losses[kind_of_loss(rows, at, top, held[index])] += length
    return counts, losses


def main():
    work = sys.argv[1]
    pieces = corpus.manifest()
    counts, losses = collections.Counter(), collections.Counter()
    with ThreadPoolExecutor(8) as pool:
        for piece_counts, piece_losses in pool.map(
            lambda pid: flows_of(work, pieces, pid), corpus.tune_pieces(pieces)
        ):
            counts.update(piece_counts)
            losses.update(piece_losses)
    music = sum(counts.values())
    share = lambda length: f"{100 * length / music:5.1f}%"
    print(f"{music:.0f} quarter notes of tune")
    print(
        f"first-ranked reading right {share(counts[True, True] + counts[True, False])}, held at the moment right {share(counts[True, True] + counts[False, True])}"
    )
    print(f"right at the moment and in the reading ranked first at the end {share(counts[True, True])}")
    print(f"wrong at the moment, right in the reading ranked first at the end {share(counts[True, False])}")
    print(f"right at the moment, wrong in the reading ranked first at the end {share(counts[False, True])}")
    print(f"wrong in both {share(counts[False, False])}")
    for kind, length in losses.most_common():
        print(f"  {share(length)} {kind}")


main()
