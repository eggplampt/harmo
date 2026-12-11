"""usage (repo root): python3 judged.py COMPARE.jsonl  -- where the judged places of r68 stand under another run."""

import json
import pathlib
import sys

rows = {}
for l in pathlib.Path(sys.argv[1]).read_text().splitlines():
    r = json.loads(l)
    if "piece" in r:
        rows.setdefault(r["piece"], []).append(r)
ev = "tools/practical/r68/evidence/"
A = {x["name"]: x for x in json.loads(pathlib.Path(ev + "verdicts/A.json").read_text())}
B = {x["name"]: x for x in json.loads(pathlib.Path(ev + "verdicts/B.json").read_text())}
tally = {}
for p in sorted(json.loads(pathlib.Path(ev + "sample.json").read_text()), key=lambda p: p["name"]):
    f = p["first_frame"]
    r = next(
        (r for r in rows.get(p["piece"], []) if r["first_frame"] <= f < r["first_frame"] + r["frames"]), None
    )
    if r is None:
        status = "not added" if p["side"] == "added" else "restored"
    else:
        after = [x.rsplit(" ", 1)[0] for x in r["after"]]
        has = p["judged"] in after
        status = (
            ("still added" if has else "not added")
            if p["side"] == "added"
            else ("restored" if has else "still dropped")
        )
    v = (A[p["name"]]["verdict"], B[p["name"]]["verdict"])
    for x in v:
        tally.setdefault((p["side"], status), {}).setdefault(x, 0)
        tally[(p["side"], status)][x] += 1
    print(p["name"], p["side"], p["judged"], v, "->", status)
for k, v in sorted(tally.items()):
    print(k, v)
