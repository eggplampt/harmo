"""Counts the two judges' verdicts of a round 68 sample by side (added or no longer offered) and by bench verdict.

usage: python3 tools/practical/r68/score.py tools/practical/r68/SAMPLE_DIR
"""

import collections
import json
import pathlib
import sys

d = sys.argv[1]
s = {x["name"]: x for x in json.loads(pathlib.Path(f"{d}/sample.json").read_text())}
A = {x["name"]: x for x in json.loads(pathlib.Path(f"{d}/verdicts/A.json").read_text())}
B = {x["name"]: x for x in json.loads(pathlib.Path(f"{d}/verdicts/B.json").read_text())}
for side in ["added", "dropped"]:
    c, k = collections.Counter(), collections.Counter()
    byv = collections.defaultdict(collections.Counter)
    for n, x in s.items():
        if x["side"] != side:
            continue
        for J in (A, B):
            c[J[n]["verdict"]] += 1
            k[J[n]["key_verdict"]] += 1
            byv[x["verdict"]][J[n]["verdict"]] += 1
    print(side, "chord", dict(c), "key", dict(k))
    for v, cc in byv.items():
        print("   bench", v, dict(cc))
print("agree", sum(A[n]["verdict"] == B[n]["verdict"] for n in s), "of", len(s))
