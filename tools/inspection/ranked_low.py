"""Sums the output of `harmo probe-ranked-low` (round 36) into tables.

usage: uv run tools/inspection/ranked_low.py FILE.jsonl
       uv run tools/inspection/ranked_low.py --contrast FILE.jsonl
       uv run tools/inspection/ranked_low.py --form FILE.jsonl
       uv run tools/inspection/ranked_low.py --by-gap FILE.jsonl

Without --contrast, FILE is the probe's default output: one line per expert label left out of the readings
offered. It prints how much of it the search holds, and for the held labels, the rule that pushes each furthest
below the reading ranked first, as a share of their frames, both over all of them and where nothing offered is
acceptable.

With --contrast, FILE is the output of `harmo probe-ranked-low --contrast`: readings held but not offered within
the offer margin. Those offered beyond it, in a related key, are left out here, since they need no lifting. For those just outside the offer margin (a gap of 1.75 to 4), it counts, for each rule and each relation between
the reading and the one ranked first, the frames where the rule alone keeps the reading out of the margin (its
push exceeds the gap less the margin), split into gains (the reading acceptable, the first unexplained) and
losses (the reading unexplained, the first acceptable). A rule could lift such readings into the offer without
lowering the checks only where its gains outweigh its losses.

With --form, FILE is the output of `harmo probe-ranked-low --contrast --form TRIAL.json` (round 37), which also
gives each reading's gap under a trial's rules. It counts the readings the trial would lift into the offer margin
(a gap of at least 1.75 before, less after), split into gains and losses as above and by relation, and the
readings whose gap the trial changes at all. A trial is worth benching only if its gains outnumber its losses.

With --by-gap, FILE is the output of `harmo probe-ranked-low --contrast --offer-margin 0` (round 38), which lists
the readings held beside the first, offered or not, those in a related key included. It gives, for each way a reading differs from the first, the
share of its frames that are acceptable in bands of the score gap, so that it shows where the gap tells
acceptable readings from unexplained ones.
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
        if not MARGIN <= r["gap"] < BAND_END or r["first"] == "-" or r.get("offered"):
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


def form(rows):
    lifted, changed = collections.Counter(), collections.Counter()
    for r in rows:
        if r.get("form_gap") is None or r["first"] == "-" or r.get("offered"):
            continue
        acceptable, first_acceptable = r["category"] != "unexplained", r["first_category"] != "unexplained"
        kind = (
            "gain"
            if acceptable and not first_acceptable
            else "loss"
            if first_acceptable and not acceptable
            else "neither"
        )
        if abs(r["form_gap"] - r["gap"]) >= 0.005:
            changed[(kind, "lower" if r["form_gap"] < r["gap"] else "higher")] += r["frames"]
        if r["gap"] >= MARGIN > r["form_gap"]:
            lifted[(kind, relation(r["label"], r["first"]))] += r["frames"]
            lifted[(kind, "all")] += r["frames"]
            lifted[("acceptable" if acceptable else "unexplained", "all")] += r["frames"]
    print("frames of held readings whose gap the trial changes:")
    for (kind, way), count in sorted(changed.items()):
        print(f"  {kind:8s} {way:7s} {count:9d}")
    print("frames of held readings the trial lifts into the offer margin:")
    print(f"{'relation':14s} {'gains':>8s} {'losses':>8s} {'neither':>8s} ratio")
    for kind in ["all", "other key", "parallel key", "applied", "same root", "other root"]:
        g, lost, other = lifted[("gain", kind)], lifted[("loss", kind)], lifted[("neither", kind)]
        print(f"{kind:14s} {g:8d} {lost:8d} {other:8d} {g / max(lost, 1):5.2f}")
    good, poor = lifted[("acceptable", "all")], lifted[("unexplained", "all")]
    print(f"lifted, whatever the first: acceptable {good}, unexplained {poor}, ratio {good / max(poor, 1):.2f}")


BANDS = [0.0, 1.0, MARGIN, 2.5, BAND_END]


def by_gap(rows):
    shares = collections.Counter()
    totals = collections.Counter()
    for r in rows:
        way = r["differs_in"] if r["differs_in"] != "key" else f"key: {r['relation']}"
        band = max([b for b in BANDS if r["gap"] >= b], default=BANDS[0])
        shares[(way, band)] += r["frames"] * (r["category"] != "unexplained")
        totals[(way, band)] += r["frames"]
    ways = collections.Counter()
    for (way, _), frames in totals.items():
        ways[way] += frames
    print(f"{'differs in':40s} " + " ".join(f"{'gap >= ' + str(b):>12s}" for b in BANDS))
    for way, _ in ways.most_common():
        cells = [f"{shares[(way, b)] / totals[(way, b)]:12.2f}" if totals[(way, b)] else f"{'-':>12s}" for b in BANDS]
        print(f"{way:40s} " + " ".join(cells))


def main():
    if sys.argv[1] == "--by-gap":
        by_gap(records(sys.argv[2]))
        return
    if sys.argv[1] == "--form":
        form(records(sys.argv[2]))
        return
    if sys.argv[1] == "--contrast":
        contrast(records(sys.argv[2]))
        return
    rows = records(sys.argv[1])
    summarize(rows, "all")
    summarize([r for r in rows if not r["offered_acceptable"]], "where nothing offered is acceptable")


main()
