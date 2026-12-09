"""Sums the output of `harmo probe-ranked-low` (round 36) into tables.

usage: uv run tools/inspection/ranked_low.py FILE.jsonl
       uv run tools/inspection/ranked_low.py --contrast FILE.jsonl

Without --contrast, FILE is the probe's default output: one line per expert label left out of the readings
offered. It prints how much of it the search holds, and for the held labels, the rule that pushes each furthest
below the reading ranked first, as a share of their frames, both over all of them and where nothing offered is
acceptable.

With --contrast, FILE is the output of `harmo probe-ranked-low --contrast`: readings held but not offered.
For those just outside the offer margin (a gap of 1.75 to 4), it counts, for each rule and each relation between
the reading and the one ranked first, the frames where the rule alone keeps the reading out of the margin (its
push exceeds the gap less the margin), split into gains (the reading acceptable, the first unexplained) and
losses (the reading unexplained, the first acceptable). A rule could lift such readings into the offer without
lowering the checks only where its gains outweigh its losses.
"""

import collections
import json
import sys

MARGIN = 1.75
BAND_END = 4.0


def records(path):
    with open(path) as lines:
        return [json.loads(line) for line in lines]


def largest_push(record):
    pushes = [d for d in record["rules"] if d["amount"] > 0]
    return max(pushes, key=lambda d: d["amount"])["rule"] if pushes else None


def summarize(rows, title):
    held = [r for r in rows if r["held"]]
    frames = sum(r["frames"] for r in rows)
    held_frames = sum(r["frames"] for r in held)
    print(
        f"--- {title}: {frames} frames of labels not offered, {100 * held_frames / max(frames, 1):.1f}% held"
    )
    worst = collections.Counter()
    for r in held:
        worst[largest_push(r)] += r["frames"]
    for rule, count in worst.most_common(10):
        print(f"  {rule}: {100 * count / max(held_frames, 1):.1f}%")


def relation(label, first):
    figure, key = label.split(" in ")
    first_figure, first_key = first.split(" in ")
    if key != first_key:
        return "parallel key" if key.lower() == first_key.lower() else "other key"
    if "/" in figure or "/" in first_figure:
        return "applied"
    roots = ["".join(c for c in f if c in "IViv").lower() for f in (figure, first_figure)]
    return "same root" if roots[0] == roots[1] else "other root"


def contrast(rows):
    gains, losses = collections.Counter(), collections.Counter()
    for r in rows:
        if not MARGIN <= r["gap"] < BAND_END or r["first"] == "-":
            continue
        acceptable, first_acceptable = r["category"] != "unexplained", r["first_category"] != "unexplained"
        tally = (
            gains
            if acceptable and not first_acceptable
            else losses
            if first_acceptable and not acceptable
            else None
        )
        if tally is None:
            continue
        kind = relation(r["label"], r["first"])
        for d in r["rules"]:
            if d["amount"] > 0 and r["gap"] - d["amount"] < MARGIN:
                tally[(d["rule"], kind)] += r["frames"]
    print(f"{'rule':36s} {'relation':14s} {'gains':>8s} {'losses':>8s} ratio")
    keys = sorted(set(gains) | set(losses), key=lambda k: -(gains[k] + losses[k]))
    for rule, kind in keys[:30]:
        g, lost = gains[(rule, kind)], losses[(rule, kind)]
        print(f"{rule:36s} {kind:14s} {g:8d} {lost:8d} {g / max(lost, 1):5.2f}")


def main():
    if sys.argv[1] == "--contrast":
        contrast(records(sys.argv[2]))
        return
    rows = records(sys.argv[1])
    summarize(rows, "all")
    summarize([r for r in rows if not r["offered_acceptable"]], "where nothing offered is acceptable")


main()
