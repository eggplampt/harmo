"""Sums the output of `harmo probe-spoils --blame`: why the moment's reading of a stretch loses to the top's.

usage: harmo probe-spoils --set tune --blame > BLAME.jsonl
       uv run tools/inspection/blame.py BLAME.jsonl [LABELLED_FRAMES]

The decisive comparison is the merge: where the top's path opens the segment that a hybrid (the
moment's reading of the stretch with the top's reading of the music after the near window) would
need, the hybrid's lead-in loses to the top's. Its gap is split into four parts, each positive
where it favours the top:
- stretch: charges for music up to the stretch's end;
- alike: charges for later music that both paths read the same way (the same reading of the slice,
  in a segment with the same or other boundaries): costs not about the stretch's own music;
- near: charges for later music the paths read differently, within 2 quarter notes after the stretch:
  evidence a listener also uses;
- far: the same for music heard later than that: hindsight.
A slice charge is placed at its slice, a close at its segment's last slice, other hooks at its first.
A stretch's class is its largest positive part; `no gap` where the top did not lead; `no merge`
where the top's segment over the stretch runs on or a hybrid was held to the end.
The same split at the slice where the moment's path itself was lost is printed for comparison.
"""

import collections
import json
import sys

PARTS = ["stretch", "alike", "near", "far"]
CLASSES = PARTS + ["no gap", "no merge"]
SHAPES = [
    "in the key: another chord",
    "in the key: only the inversion",
    "key: another key",
    "key: the next key, taken early",
    "key: the key on both sides (the excursion is not taken)",
    "key: the previous key, kept late",
]


def part_of(blame):
    return "alike" if blame["reading"].startswith("alike") else blame["zone"]


def parts(blames):
    sums = dict.fromkeys(PARTS, 0.0)
    for blame in blames:
        sums[part_of(blame)] += blame["amount"]
    return sums


def class_of(row):
    merge = row["merge"]
    if merge is None:
        return "no merge"
    if merge["gap"] <= 0:
        return "no gap"
    sums = parts(merge["blames"])
    return max(PARTS, key=lambda part: sums[part])


def frames_of(rows):
    return sum(row["frames"] for row in rows)


def percent(count, total):
    return f"{100 * count / total:.1f}%" if total else "-"


def class_line(rows):
    counts = collections.Counter()
    for row in rows:
        counts[class_of(row)] += row["frames"]
    total = frames_of(rows)
    return "  ".join(f"{name} {percent(counts[name], total)}" for name in CLASSES if counts[name])


def class_table(rows, labelled):
    share = f", {100 * frames_of(rows) / labelled:.2f}% of labelled" if labelled else ""
    print(f"  all ({frames_of(rows)} frames{share}): {class_line(rows)}")
    for shape in SHAPES:
        chosen = [row for row in rows if row["shape"] == shape]
        print(f"  {shape} ({frames_of(chosen)}): {class_line(chosen)}")


def gap_parts(rows, gap_of, label):
    gapped = [(row, gap_of(row)) for row in rows]
    gapped = [(row, found) for row, found in gapped if found and found["gap"] > 0]
    weight = sum(row["frames"] * found["gap"] for row, found in gapped)
    sums = collections.Counter()
    for row, found in gapped:
        for part, amount in parts(found["blames"]).items():
            sums[part] += row["frames"] * amount
    line = ", ".join(f"{part} {sums[part] / weight:+.2f}" for part in PARTS)
    mean = weight / frames_of([row for row, _ in gapped])
    print(f"  {label}: mean gap {mean:.2f}; parts' shares of the summed gap: {line}")


def hook_places(rows):
    sums, weight = collections.Counter(), 0.0
    for row in rows:
        merge = row["merge"]
        if not merge or merge["gap"] <= 0:
            continue
        weight += row["frames"] * merge["gap"]
        for blame in merge["blames"]:
            part = part_of(blame)
            part = f"{part} ({blame['zone']})" if part == "alike" else part
            sums[f"{blame['hook']} on a {blame['place']} segment, {part}"] += row["frames"] * blame["amount"]
    largest = sorted(sums.items(), key=lambda item: -abs(item[1]))[:8]
    print("  at the merge, by hook, segment and part: " + "; ".join(f"{k} {v / weight:+.2f}" for k, v in largest))


def class_rules(rows, count=6):
    for name in PARTS:
        chosen = [row for row in rows if class_of(row) == name]
        frames = frames_of(chosen)
        if not frames:
            continue
        gap = sum(row["frames"] * row["merge"]["gap"] for row in chosen)
        rules = collections.Counter()
        for row in chosen:
            for blame in row["merge"]["blames"]:
                rules[blame["rule"]] += row["frames"] * blame["amount"]
        largest = sorted(rules.items(), key=lambda item: -abs(item[1]))[:count]
        text = ", ".join(f"{rule} {amount / frames:+.2f} ({amount / gap:+.0%})" for rule, amount in largest)
        print(f"  class {name} ({frames} frames, mean gap {gap / frames:.2f}): {text}")


def bucket(value, bounds):
    return next(bound for bound in bounds if value <= bound + 1e-6)


def spread(rows, value_of, bounds):
    counts = collections.Counter()
    for row in rows:
        value = value_of(row)
        if value is not None:
            counts[bucket(value, bounds)] += row["frames"]
    total = frames_of(rows)
    return ", ".join(f"<= {bound:g}: {percent(counts[bound], total)}" for bound in bounds if counts[bound])


def timing(rows):
    parted = collections.Counter()
    for row in rows:
        after, duration = row["parted_after"], row["end"] - row["time"]
        if after is None:
            parted["no common ancestor"] += row["frames"]
        else:
            parted["before" if after < 0 else "inside" if after < duration else "after"] += row["frames"]
    total = frames_of(rows)
    print("  the paths part (against the stretch): "
          + ", ".join(f"{k} {percent(v, total)}" for k, v in parted.most_common()))
    bounds = [0, 1, 2, 4, 8, 16, float("inf")]
    merge_after = lambda row: row["merge"] and row["merge"]["after"]
    print(f"  the merge, quarters after the stretch's end: {spread(rows, merge_after, bounds)}")
    losses = collections.Counter(row["loss"] for row in rows for _ in range(row["frames"]))
    print("  the moment's path is lost by: " + ", ".join(f"{k} {percent(v, total)}" for k, v in losses.most_common()))
    pruned = [row for row in rows if row["loss"] in ("pruned", "renamed")]
    print(f"  pruned or renamed, quarters after the stretch's end: {spread(pruned, lambda r: r['lost_after'], bounds)}")


def net_rules(spoiled, corrected, count=12):
    flows = {"spoiled": spoiled, "corrected": corrected}
    means = {}
    for flow, rows in flows.items():
        sums = collections.Counter()
        for row in rows:
            if class_of(row) not in PARTS:
                continue
            for blame in row["merge"]["blames"]:
                sums[f"{blame['rule']} [{part_of(blame)}]"] += row["frames"] * blame["amount"]
        means[flow] = {key: amount / frames_of(rows) for key, amount in sums.items()}
    keys = set(means["spoiled"]) | set(means["corrected"])
    weight = lambda flow, key: means[flow].get(key, 0.0)
    ranked = sorted(keys, key=lambda k: -(weight("spoiled", k) - weight("corrected", k)))
    print("  rule [part]: mean charge at the merge favouring the top, per spoiled and per corrected frame;")
    print("  first the rules that weigh more in spoiling, last those that weigh more in correcting")
    for key in ranked[:count] + ["..."] + ranked[-count:]:
        if key == "...":
            print("    ...")
        else:
            print(f"    {weight('spoiled', key):+.3f} {weight('corrected', key):+.3f}  {key}")


def examples(rows, count=16):
    chosen, seen = [], collections.Counter()
    for row in sorted(rows, key=lambda r: -r["frames"]):
        name = class_of(row)
        small = row["merge"] is None or row["merge"]["gap"] < 0.1
        if small or name not in PARTS or seen[name, row["shape"]] >= 1 or seen[name] >= 5 or seen[row["piece"]]:
            continue
        seen[name, row["shape"]] += 1
        seen[name] += 1
        seen[row["piece"]] += 1
        chosen.append(row)
    for row in chosen[:count]:
        merge = row["merge"]
        rules = collections.Counter()
        for blame in merge["blames"]:
            rules[f"{blame['rule']} [{blame['hook']}, {blame['place']} segment, {part_of(blame)}]"] += blame["amount"]
        top = ", ".join(f"{k} {v:+.2f}" for k, v in sorted(rules.items(), key=lambda i: -abs(i[1]))[:3])
        print(f"  {row['piece']} m. {row['measure']} t={row['time']:g} ({row['frames']} frames): "
              f"{row['now']} -> {row['top']}; {row['shape']}; class {class_of(row)}; "
              f"merge {merge['after']:+g} q, gap {merge['gap']:.2f}; {top}")


def main():
    rows = [json.loads(line) for line in open(sys.argv[1])]
    labelled = int(sys.argv[2]) if len(sys.argv) > 2 else 0
    flows = {flow: [row for row in rows if row["flow"] == flow] for flow in ("spoiled", "corrected")}
    for name, chosen in flows.items():
        print(f"{name}: {len(chosen)} stretches")
        class_table(chosen, labelled)
        gap_parts(chosen, lambda row: row["merge"], "at the merge")
        gap_parts(chosen, lambda row: row if row["loss"] != "no keeper" else None, "where the moment's path is lost")
        hook_places(chosen)
        class_rules(chosen)
        timing(chosen)
        print()
    print("net rules")
    net_rules(flows["spoiled"], flows["corrected"])
    print()
    print("examples (spoiled)")
    examples(flows["spoiled"])


if __name__ == "__main__":
    main()
