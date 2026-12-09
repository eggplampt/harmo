"""Draws the places for the listener-memory study: where the engine goes wrong on `tune`, and some at random.

usage: uv run tools/inspection/listener_sample.py WORK_DIR RUN.json RANKED_LOW.jsonl [SEED]

RUN.json is a run of `harmo bench --set tune`; RANKED_LOW.jsonl is the output of
`harmo probe-ranked-low --set tune --offer-lag 8`, so that both judge the readings offered two bars after
each moment. Every frame the main expert labels falls into at most one stratum:
- `none`: no reading offered is acceptable;
- `order`: an unexplained reading is listed ahead of an acceptable one;
- `held-low`: the readings offered are in order but none is right or written differently, and the search
  still holds the main expert's reading below them;
- `dropped`: the same, but no hypothesis the search holds reads the moment as the main expert does.
A `random` stratum draws from every labelled frame. Frames are drawn with equal chance, so a stratum's
places fall where its music is; at most one place is drawn from a piece in each stratum. The sample is
written to WORK_DIR/listener-sample.json and printed.
"""

import json
import random
import sys

import corpus

FRAME = 0.125
COUNTS = {"none": 30, "order": 20, "held-low": 15, "dropped": 15, "random": 20}


def labelled_times(work, pid):
    """Returns the time of each frame that the main expert labels, from the rows of `harmo inspect`."""
    times = []
    for row in corpus.rows(work, pid):
        if row["expert"]:
            count = round(row["length"] / FRAME)
            times += [row["time"] + i * FRAME for i in range(count)]
    return times


def moment_letters(runs):
    """Expands the run-length order string of a piece into one letter per labelled frame."""
    letters, length = [], ""
    for c in runs:
        if c.isdigit():
            length += c
        else:
            letters += [c] * int(length)
            length = ""
    return letters


def ranked_low_records(path):
    """Returns the main expert's records of `probe-ranked-low`, by piece, sorted by time."""
    by_piece = {}
    for line in open(path):
        record = json.loads(line)
        if record["expert"] == 0:
            by_piece.setdefault(record["piece"], []).append(record)
    return {pid: sorted(records, key=lambda r: r["time"]) for pid, records in by_piece.items()}


def record_at(records, time):
    """Returns the record of the slice that holds a time, or None."""
    found = None
    for record in records:
        if record["time"] > time + 1e-6:
            break
        found = record
    if found and time < found["time"] + found["frames"] * FRAME + 1e-6:
        return found
    return None


def stratum_of(letter, record):
    if letter == ".":
        return "none"
    if letter == "u":
        return "order"
    if record and record["offered_best"] == "Defensible":
        return "held-low" if record["held"] else "dropped"
    return None


def candidates(work, run, low):
    """Yields (stratum, piece, time, record) for every labelled frame, and again for the random stratum."""
    for piece in run["pieces"]:
        pid = piece["id"]
        letters = moment_letters(piece["offered"].get("moments", ""))
        times = labelled_times(work, pid)
        # `inspect` gives its last row one quarter note, so a longer final label leaves frames to add.
        times += [times[-1] + (i + 1) * FRAME for i in range(len(letters) - len(times))] if times else []
        if len(letters) != len(times):
            print(f"skipped {pid}: {len(letters)} moments, {len(times)} labelled frames", file=sys.stderr)
            continue
        records = low.get(pid, [])
        for letter, time in zip(letters, times):
            record = record_at(records, time)
            stratum = stratum_of(letter, record)
            if stratum:
                yield stratum, pid, time, letter, record
            yield "random", pid, time, letter, record


def draw(pool, count, rng):
    """Draws frames with equal chance, at most one per piece."""
    rng.shuffle(pool)
    chosen, pieces = [], set()
    for item in pool:
        if item[1] not in pieces:
            chosen.append(item)
            pieces.add(item[1])
        if len(chosen) == count:
            break
    return chosen


def place(stratum, number, item):
    _, pid, time, letter, record = item
    return {
        "name": f"{stratum}-{number:02d}",
        "stratum": stratum,
        "piece": pid,
        "time": time,
        "measure": record["measure"] if record else None,
        "order": {".": "none acceptable", "u": "misordered", "a": "in order"}[letter],
        "expert_label": record["label"] if record else None,
        "first": record["first"] if record else None,
        "expert_held": record["held"] if record else None,
        "offered_best": record["offered_best"] if record else None,
    }


def main():
    work, run_path, low_path = sys.argv[1:4]
    rng = random.Random(int(sys.argv[4]) if len(sys.argv) > 4 else 1)
    run = json.load(open(run_path))
    pools = {name: [] for name in COUNTS}
    for item in candidates(work, run, ranked_low_records(low_path)):
        pools[item[0]].append(item)
    sizes = {name: len(pool) for name, pool in pools.items()}
    sample = [
        place(name, i + 1, item)
        for name in COUNTS
        for i, item in enumerate(draw(pools[name], COUNTS[name], rng))
    ]
    result = {"frames": sizes, "places": sample}
    (corpus.pathlib.Path(work) / "listener-sample.json").write_text(json.dumps(result, indent=1))
    print(json.dumps(result, indent=1))


if __name__ == "__main__":
    main()
