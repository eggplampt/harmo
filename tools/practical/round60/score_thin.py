"""Tallies the judges' answers on the sample of moments whose notes state no chord, by stratum.

usage: python3 tools/practical/round60/score_thin.py [tools/practical/round60/thin]

The directory holds sample.json, drawn by draw_thin.py with each place's stratum, and verdicts/*.json, the
answers of the judges, two to each place, given the notes alone (judging.txt).
"""

import json
import pathlib
import sys
from collections import Counter, defaultdict

FIELDS = ("texture", "readings", "expert")


def main():
    root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else pathlib.Path(__file__).parent / "thin")
    strata = {p["name"]: p["stratum"] for p in json.loads((root / "sample.json").read_text())}
    answers = defaultdict(list)
    for path in sorted((root / "verdicts").glob("*.json")):
        for answer in json.loads(path.read_text()):
            answers[answer["name"]].append(answer)
    tally = defaultdict(Counter)
    agreed = Counter()
    for name, given in answers.items():
        for field in FIELDS:
            tally[(strata[name], field)].update(answer[field] for answer in given)
            agreed[field] += len({answer[field] for answer in given}) == 1
    for (stratum, field), counts in sorted(tally.items()):
        total = sum(counts.values())
        print(f"{stratum}, {field}: " + ", ".join(f"{k} {c}/{total}" for k, c in counts.most_common()))
    print(f"judges agree on {dict(agreed)} of {len(answers)} places")


main()
