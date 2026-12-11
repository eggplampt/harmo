"""Draws a blind sample of the readings that a change to what is offered adds and drops, in the format of
tools/practical/evidence-trial/evidence/sample.json (one entry per place, with `side` "added" or "dropped").

usage (from the repository root):
  ./target/release/harmo compare-runs BEFORE.json AFTER.json --json > compare.jsonl
  python3 draw.py compare.jsonl OUT.json [SEED [COUNT_PER_SIDE]]

A reading counts as added where AFTER offers it at a place of compare-runs (a run of frames with the same lists)
and BEFORE does not, and as dropped the other way round. `verdict` is the bench's on the whole label, `first` the
first reading of the list the reading belongs to. Each side is drawn going round the collections of `tune` (leaving
out those of fewer than ten pieces), each piece at most once per side, each place weighted by its frames; the two
sides are then shuffled together and named C001, C002, ... The judges' texts can then be written with
tools/practical/r66/texts.py OUT.json WORK_DIR TEXT_DIR PLACES.json, as for the evidence trial.
"""

import json
import pathlib
import random
import sys

SMALL = {"tune-keyboard_other", "tune-variations_and_grounds"}
VERDICTS = {"r": "right", "w": "written differently", "d": "defensible", "t": "tendency", "u": "unexplained"}


def rows_of(path):
    added, dropped, seen = [], [], set()
    for line in pathlib.Path(path).read_text().splitlines():
        row = json.loads(line)
        if "piece" not in row or (row["piece"], row["first_frame"]) in seen:
            continue
        seen.add((row["piece"], row["first_frame"]))
        labels = {side: [r.rsplit(" ", 1) for r in row[side]] for side in ("before", "after")}
        for side, other, out in (("after", "before", added), ("before", "after", dropped)):
            others = {label for label, _ in labels[other]}
            for label, letters in labels[side]:
                if label in others:
                    continue
                out.append(
                    {
                        "piece": row["piece"],
                        "place": row["place"],
                        "time": row["first_frame"] / 8,
                        "first_frame": row["first_frame"],
                        "frames": row["frames"],
                        "first": labels[side][0][0],
                        "judged": label,
                        "verdict": VERDICTS[letters[0]],
                        "layer": "whole",
                    }
                )
    return added, dropped


def draw(rows, collection, rng, count):
    pools = {}
    for row in rows:
        coll = collection.get(row["piece"])
        if coll and coll not in SMALL:
            pools.setdefault(coll, []).append(row)
    order = sorted(pools)
    rng.shuffle(order)
    used, sample = set(), []
    while len(sample) < count:
        progress = False
        for coll in order:
            pool = [row for row in pools[coll] if row["piece"] not in used]
            if not pool or len(sample) == count:
                continue
            row = rng.choices(pool, weights=[r["frames"] for r in pool])[0]
            used.add(row["piece"])
            sample.append({**row, "group": "whole", "collection": coll})
            progress = True
        if not progress:
            break
    return sample


def summary(name, rows):
    frames = {}
    for r in rows:
        frames[r["verdict"]] = frames.get(r["verdict"], 0) + r["frames"]
    print(f"{name}: {len(rows)} readings over {sum(r['frames'] for r in rows)} frames, by verdict {frames}")


def main():
    seed = int(sys.argv[3]) if len(sys.argv) > 3 else 68
    count = int(sys.argv[4]) if len(sys.argv) > 4 else 16
    manifest = json.loads(pathlib.Path("data/manifest.json").read_text())
    pieces = manifest["pieces"] if isinstance(manifest, dict) else manifest
    collection = {p["id"]: next((s for s in p["sets"] if s.startswith("tune-")), None) for p in pieces}
    added, dropped = rows_of(sys.argv[1])
    summary("added", added)
    summary("dropped", dropped)
    rng = random.Random(seed)
    sample = [{**r, "side": "added"} for r in draw(added, collection, rng, count)]
    sample += [{**r, "side": "dropped"} for r in draw(dropped, collection, rng, count)]
    rng.shuffle(sample)
    for index, place in enumerate(sample, 1):
        place["name"] = f"C{index:03d}"
    pathlib.Path(sys.argv[2]).write_text(json.dumps(sample, indent=1, ensure_ascii=False))
    print(len(sample), "places")


if __name__ == "__main__":
    main()
