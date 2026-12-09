"""Says, at each place of the listener-memory sample, whether the main expert's reading is offered.

usage: python3 tools/inspection/listener_places.py SAMPLE.json RANKED_LOW.jsonl [KINDS]

RANKED_LOW.jsonl is the output of `harmo probe-ranked-low --offer-lag 8` on the pieces of the sample,
under the engine settings to judge. A place where the main expert's label has no record is one where
it is offered; elsewhere the record gives the best verdict among the readings offered. KINDS, a
comma-separated list of kinds of context, keeps only the places whose judge named one of them.
"""

import json
import pathlib
import sys

JUDGMENTS = pathlib.Path(__file__).parent / "listener" / "judgments"


def judged_kinds():
    kinds = {}
    for path in JUDGMENTS.glob("*.json"):
        for judgment in json.loads(path.read_text()):
            kinds[judgment["name"]] = {judgment["primary"], *judgment.get("secondary", [])}
    return kinds


def main():
    sample = json.loads(pathlib.Path(sys.argv[1]).read_text())["places"]
    wanted = set(sys.argv[3].split(",")) if len(sys.argv) > 3 else None
    kinds = judged_kinds()
    records = {}
    for line in open(sys.argv[2]):
        record = json.loads(line)
        if record["expert"] == 0:
            records.setdefault(record["piece"], []).append(record)
    offered = 0
    shown = 0
    for place in sample:
        if wanted and not (kinds.get(place["name"], set()) & wanted):
            continue
        shown += 1
        here = [
            r
            for r in records.get(place["piece"], [])
            if r["time"] <= place["time"] + 1e-6 < r["time"] + r["frames"] * 0.125
        ]
        verdict = "offered" if not here else f"{here[0]['offered_best']:<11} first {here[0]['first']}"
        offered += not here
        print(f"{place['name']:<12} {verdict}")
    print(f"expert's reading offered at {offered} of {shown} places")


if __name__ == "__main__":
    main()
