"""Lists the places of a fixed sample whose label has changed, for judging again.

usage: uv run tools/practical/changed.py BEFORE.json AFTER.json CHANGED.json

BEFORE.json and AFTER.json are outputs of `harmo practical-sample --at` on the same list of
moments, on two versions of the engine. CHANGED.json keeps the places of AFTER.json whose engine
label differs from BEFORE.json's and is not now an expert's own (stratum "right"), each with the
earlier label in `before`. `packets.py CHANGED.json OUT_DIR 1` builds their packets; their verdicts
replace the earlier ones of the same names.
"""

import json
import pathlib
import sys


def main():
    before = {place["name"]: place for place in json.loads(pathlib.Path(sys.argv[1]).read_text())}
    after = json.loads(pathlib.Path(sys.argv[2]).read_text())
    changed = [
        {**place, "before": before[place["name"]]["engine"]}
        for place in after
        if place["name"] in before
        and place["engine"] != before[place["name"]]["engine"]
        and place["stratum"] != "right"
    ]
    pathlib.Path(sys.argv[3]).write_text(json.dumps(changed, indent=1, ensure_ascii=False) + "\n")
    now_right = sum(
        p["name"] in before and p["engine"] != before[p["name"]]["engine"] and p["stratum"] == "right"
        for p in after
    )
    print(
        f"{len(changed)} places changed and to be judged again; {now_right} changed to an expert's own label"
    )
    for place in changed:
        print(
            f"  {place['name']} {place['piece']} m{place['measure']}: {place['before']} -> {place['engine']}"
        )


main()
