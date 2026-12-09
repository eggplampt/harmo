"""Counts how often each fact a listener's memory would hold favours a good reading over a poor one.

usage: uv run tools/inspection/memory_facts.py FILE.jsonl [--near] [--by-difference]

FILE is the output of `harmo probe-ranked-low --contrast` or of `harmo probe-lost --facts`. Each line pairs a
reading ranked above with one ranked below it, gives the practical verdict of each (`first_category` above,
`category` below) and the facts that favour one of them (`facts`, each `above` or `below`).

A pair is a **gain** where the reading below is acceptable (right, written differently or defensible) and the
one above is unexplained, and a **loss** where the reverse holds. For each fact the table gives, in frames:
- `good up`: gains where the fact favours the reading below, which it would lift;
- `poor up`: losses where the fact favours the reading below;
- `ratio`: good up for each poor up. Lifting at random gives the ratio of all gains to all losses, printed
  first, and `x random` is the ratio as a multiple of it;
- `good kept`, `poor kept`: losses and gains where the fact favours the reading above, which it would keep
  above; a fact that tells good readings from poor ones has a high `good kept` for each `poor kept` as well;
- `pairs`: the gains and losses where the fact favours either reading, as a sample size.

With --near, only pairs whose reading below lies within 4 points of the best are counted, those a fact could
most easily lift into the readings offered. With --by-difference, the table is given again for each way the
two readings differ (`differs_in`: in key, in chord, or in both).
"""

import collections
import json
import sys

NEAR = 4.0


def is_acceptable(category):
    return category != "unexplained"


def records(path, near):
    with open(path) as lines:
        for line in lines:
            record = json.loads(line)
            if not (near and record.get("gap", 0.0) >= NEAR):
                yield record


def tally(rows):
    frames = collections.Counter()
    pairs = collections.Counter()
    totals = collections.Counter()
    for record in rows:
        below, above = is_acceptable(record["category"]), is_acceptable(record["first_category"])
        if below == above:
            continue
        kind = "gain" if below else "loss"
        totals[kind] += record["frames"]
        totals[kind + " pairs"] += 1
        for fact, side in record["facts"].items():
            frames[(fact, kind, side)] += record["frames"]
            pairs[fact] += 1
    return frames, pairs, totals


def ratio(top, bottom):
    return f"{top / bottom:6.2f}" if bottom else "     -"


def table(rows):
    frames, pairs, totals = tally(rows)
    gains, losses = totals["gain"], totals["loss"]
    print(f"gains {gains} frames ({totals['gain pairs']} pairs), ", end="")
    print(f"losses {losses} frames ({totals['loss pairs']} pairs)")
    print(f"lifting at random: {ratio(gains, losses)} good for each poor (1 in {losses / max(gains, 1):.1f})")
    print(
        f"{'fact':26s} {'good up':>9s} {'poor up':>9s} {'ratio':>6s} {'x random':>8s} "
        f"{'good kept':>10s} {'poor kept':>10s} {'ratio':>6s} {'pairs':>7s}"
    )
    for fact in sorted(pairs, key=lambda f: -pairs[f]):
        good_up, poor_up = frames[(fact, "gain", "below")], frames[(fact, "loss", "below")]
        good_kept, poor_kept = frames[(fact, "loss", "above")], frames[(fact, "gain", "above")]
        against_random = ratio(good_up * losses, poor_up * max(gains, 1))
        print(
            f"{fact:26s} {good_up:9d} {poor_up:9d} {ratio(good_up, poor_up)} {against_random:>8s} "
            f"{good_kept:10d} {poor_kept:10d} {ratio(good_kept, poor_kept)} {pairs[fact]:7d}"
        )


def main():
    rows = list(records(sys.argv[1], "--near" in sys.argv))
    table(rows)
    if "--by-difference" in sys.argv:
        for way in sorted({r["differs_in"] for r in rows}):
            print(f"\n--- differs in {way}")
            table([r for r in rows if r["differs_in"] == way])


main()
