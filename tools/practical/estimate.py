"""Writes the judges' estimate of how much of the music is wrong, for `harmo results` to report.

usage: uv run tools/practical/estimate.py [OUT.json]

It reads the sample of seed 1 with its verdicts and the control places with theirs, from
tools/practical, and writes tools/practical/estimate.json unless another path is given:
- the share of the music that the judges call wrong, with a 95% interval, as `score.py` estimates it;
- how many control places the earlier surveys called wrong, and how many of those the judges
  confirmed;
- the estimate scaled by the two, which is what the earlier surveys' standard would give.
"""

import json
import pathlib
import sys

import score

HERE = pathlib.Path(__file__).parent


def verdict_files(letters):
    return sorted(str(path) for path in (HERE / "verdicts").glob(f"[{letters}]*.json"))


def main():
    places = score.load(HERE / "sample.json", verdict_files("AB"))
    wrong = next(row for row in score.estimate_rows(places) if row[0] == "wrong")
    low, high = (float(value) for value in wrong[2].strip("[]").split(", "))
    controls = score.load(HERE / "controls.json", verdict_files("C"))
    earlier = [place for place in controls if place["earlier"] == "wrong"]
    confirmed = sum(score.fractions(place)["wrong"] for place in earlier)
    estimate = {
        "set": "tune",
        "places": len(places),
        "judgements": sum(len(place["verdicts"]) for place in places),
        "wrong": float(wrong[1]),
        "low": low,
        "high": high,
        "earlier_wrong": len(earlier),
        "confirmed": round(confirmed),
        "stricter_wrong": round(float(wrong[1]) * len(earlier) / confirmed, 1),
    }
    out = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else HERE / "estimate.json"
    out.write_text(json.dumps(estimate, indent=1) + "\n")
    print(json.dumps(estimate))


main()
