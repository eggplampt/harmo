"""Sums the output of `harmo probe-spoils`: how the spoiled frames of each kind came about.

usage: harmo probe-spoils --set tune > SPOILS.jsonl
       uv run tools/inspection/spoils.py SPOILS.jsonl [shape|kind] [LABELLED_FRAMES]

For each shape (or diagnose kind) of spoiled frames, it prints:
- the share of the labelled frames, and the share whose moment's reading a final hypothesis still holds;
- how the reading ranked first at the end relates to the moment's best hypothesis: it extends it (its segment grew and
  was renamed) or it extends a rival, which leads the beam at the end (overtook) or is put first by
  the closing charges (ranking at the end), and whether that rival already read the moment so;
- each rule's mean share of the final gap between the reading ranked first at the end and the hypothesis ranked first at the end
  holding the moment's reading, positive where the rule favours the reading ranked first at the end;
- where the leading hypothesis first stopped reading the moment so: whether its own segment grew
  and was renamed or a rival took the lead, how long after the moment, and each rule's mean share of
  the gap there between the new leader and the best hypothesis still reading the moment so.
"""

import collections
import json
import sys

SMALLEST = 0.0008
DELAYS = [2.5, 3.0, 4.0, 8.0, 16.0, float("inf")]


def cause_of(row):
    if row["cause"] == "grew":
        return "grew"
    held = "rival held the first-ranked reading" if row["rival_held_top_reading"] else "rival renamed later"
    return f"{row['cause']} ({held})"


def mean_text(counter, frames):
    largest = sorted(counter.items(), key=lambda item: -abs(item[1]))[:8]
    return ", ".join(f"{rule} {amount / frames:+.2f}" for rule, amount in largest)


def add_evidence(counter, evidence, frames):
    for rule, amount in evidence:
        counter[rule] += amount * frames


def final_evidence(rows):
    for causes, label in [(("grew",), "grew"), (("overtook", "final ranking"), "rival")]:
        counter, frames = collections.Counter(), 0
        for row in rows:
            if row["evidence"] and row["cause"] in causes:
                frames += row["frames"]
                add_evidence(counter, row["evidence"], row["frames"])
        if frames:
            print(f"  rules at the end, {label} ({frames} frames): {mean_text(counter, frames)}")


def flip_summary(rows):
    frames = sum(row["frames"] for row in rows)
    ways, delays = collections.Counter(), collections.Counter()
    evidence = {(grew, side): [collections.Counter(), 0] for grew in (True, False) for side in ('then', 'since')}
    for row in rows:
        flip = row["flip"]
        if flip is None:
            ways["kept by the leader to the end; the final ranking changes it"] += row["frames"]
            continue
        grew = flip["grew"]
        ways["the leader's segment grew and was renamed" if grew else "a rival took the lead"] += row["frames"]
        delays[next(limit for limit in DELAYS if flip["delay"] <= limit)] += row["frames"]
        for side in ("then", "since"):
            if flip["evidence_then"] or flip["evidence_since"]:
                evidence[grew, side][1] += row["frames"]
                add_evidence(evidence[grew, side][0], flip[f"evidence_{side}"], row["frames"])
    for way, count in ways.most_common():
        print(f"  {100 * count / frames:5.1f}%  first change: {way}")
    flipped = sum(delays.values()) or 1
    spread = ", ".join(f"<= {limit:g}: {100 * delays[limit] / flipped:.0f}%" for limit in DELAYS)
    print(f"  delay of the first change, in quarter notes: {spread}")
    for (grew, side), (counter, counted) in evidence.items():
        if counted:
            total = sum(counter.values()) / counted
            way = "grew" if grew else "rival"
            print(f"  rules at the change, {way}, {side} ({counted} frames, sum {total:+.2f}): {mean_text(counter, counted)}")


def report(name, rows, labelled):
    frames = sum(row["frames"] for row in rows)
    held = sum(row["frames"] for row in rows if row["evidence"])
    print(
        f"\n{name}: {100 * frames / labelled:.2f}% of frames; "
        f"a final hypothesis keeps the moment's reading on {100 * held / frames:.0f}%"
    )
    causes = collections.Counter()
    for row in rows:
        causes[cause_of(row)] += row["frames"]
    for cause, count in causes.most_common():
        print(f"  {100 * count / frames:5.1f}%  {cause}")
    final_evidence(rows)
    flip_summary(rows)


def main():
    rows = [json.loads(line) for line in open(sys.argv[1])]
    field = sys.argv[2] if len(sys.argv) > 2 else "shape"
    labelled = int(sys.argv[3]) if len(sys.argv) > 3 else 1342266
    total = sum(row["frames"] for row in rows)
    print(f"spoiled: {100 * total / labelled:.2f}% of {labelled} labelled frames")
    groups = collections.defaultdict(list)
    for row in rows:
        groups[row[field]].append(row)
    for name, members in sorted(groups.items(), key=lambda item: -sum(r["frames"] for r in item[1])):
        if sum(row["frames"] for row in members) / labelled >= SMALLEST:
            report(name, members, labelled)


main()
