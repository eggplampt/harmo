"""Draws the random part of the sample of docs/design/inspection.md: moments the reading ranked first at the end gets wrong.

usage: uv run tools/inspection/sample.py WORK_DIR [SEED]

Every stretch of `tune` where the reading ranked first at the end differs from the main analysis is a run. Runs are
drawn with a chance proportional to their length, a fixed number from each group of collections,
at most one from a piece, and a moment is drawn within each run. The sample is written to
WORK_DIR/random-sample.json and printed.
"""

import json
import pathlib
import random
import sys

import corpus

PER_GROUP = {
    "abc_dcml": 4,
    "bps": 2,
    "early_choral": 3,
    "haydnsun": 1,
    "mps": 2,
    "lieder": 3,
    "tavern": 2,
    "textbooks": 1,
    "wirwtc": 1,
    "other": 1,
}


def group_of(pid, piece):
    """Names the group of collections a piece is drawn with."""
    collection = next(name[5:] for name in piece["sets"] if name.startswith("tune-"))
    if "liedercorpus" in pid:
        return "lieder"
    return "other" if collection in ("keyboard_other", "variations_and_grounds", "wir") else collection


def wrong_runs(work, pid):
    """Returns the runs of rows where the reading ranked first at the end differs from the expert, as (start, length)."""
    runs = []
    for row in corpus.rows(work, pid):
        if not row["differs"]:
            runs.append(None)
        elif runs and runs[-1]:
            runs[-1][1] += row["length"]
        else:
            runs.append([row["time"], row["length"]])
    return [tuple(run) for run in runs if run]


def draw(runs, count, rng):
    """Draws moments from `count` different pieces, each run weighted by its length."""
    drawn = {}
    while len(drawn) < count:
        pid, start, length = rng.choices(runs, [run[2] for run in runs])[0]
        if pid not in drawn:
            drawn[pid] = int((start + rng.random() * length) * 2) / 2
    return drawn


def main():
    work = sys.argv[1]
    rng = random.Random(int(sys.argv[2]) if len(sys.argv) > 2 else 20261208)
    pieces = corpus.manifest()
    by_group = {name: [] for name in PER_GROUP}
    for pid in corpus.tune_pieces(pieces):
        by_group[group_of(pid, pieces[pid])] += [(pid, *run) for run in wrong_runs(work, pid)]
    sample = []
    for name, count in PER_GROUP.items():
        sample += [
            {"group": name, "piece": pid, "time": time}
            for pid, time in draw(by_group[name], count, rng).items()
        ]
    pathlib.Path(work, "random-sample.json").write_text(json.dumps(sample, indent=1))
    for place in sample:
        print(place["group"], place["piece"], place["time"])


main()
