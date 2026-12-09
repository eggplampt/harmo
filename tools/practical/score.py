"""Compares judges' verdicts on a sample of places with the automatic practical verdicts.

usage: uv run tools/practical/score.py SAMPLE.json VERDICTS.json [VERDICTS.json ...]

SAMPLE.json is the output of `harmo practical-sample`: each place with the stratum it was drawn
from and that stratum's share of the music. Each VERDICTS.json is one judge's list of
{name, verdict, confidence, hindsight, reason}, as tools/practical/judging.txt asks for it.

It prints, as Markdown:
- for each stratum, how the judges' verdicts fall, and how often they call the place wrong, with a
  95% Wilson interval;
- for each automatic category, how often a judgement agrees with it;
- how often two judges of the same place agree;
- where the places carry the verdict of an earlier survey (`earlier`), how the judges fall against it;
- the share of the music that judges would call wrong, practice and so on, estimated by weighting
  each stratum's judged rates by its share of the music, with a 95% interval from resampling the
  places of each stratum.

A place judged by several judges counts each verdict as a fraction of the place.
"""

import collections
import json
import math
import pathlib
import random
import sys

VERDICTS = ("practice", "defensible", "wrong", "expert questionable")
CATEGORY_OF = {
    "written differently": "written differently",
    "defensible: key": "defensible",
    "defensible: chord": "defensible",
    "defensible: key and chord": "defensible",
    "unexplained: key": "unexplained",
    "unexplained: chord": "unexplained",
    "right": "right",
}
RESAMPLES = 10000
SEED = 1


def load(sample_path, verdict_paths):
    """Returns the sampled places, each with the list of verdicts its judges gave."""
    places = {
        place["name"]: {**place, "verdicts": []}
        for place in json.loads(pathlib.Path(sample_path).read_text())
    }
    for path in verdict_paths:
        for entry in json.loads(pathlib.Path(path).read_text()):
            verdict = entry["verdict"].strip().lower()
            if entry["name"] in places and verdict in VERDICTS:
                places[entry["name"]]["verdicts"].append({**entry, "verdict": verdict})
    return [place for place in places.values() if place["verdicts"]]


def fractions(place):
    """Returns the fraction of the place's judges that gave each verdict."""
    count = len(place["verdicts"])
    return {verdict: sum(v["verdict"] == verdict for v in place["verdicts"]) / count for verdict in VERDICTS}


def wilson(successes, total):
    """Returns the 95% Wilson interval of a proportion, in percent."""
    if total == 0:
        return (0.0, 100.0)
    z, rate = 1.96, successes / total
    centre = (rate + z * z / (2 * total)) / (1 + z * z / total)
    half = z * math.sqrt(rate * (1 - rate) / total + z * z / (4 * total * total)) / (1 + z * z / total)
    return (100 * max(0.0, centre - half), 100 * min(1.0, centre + half))


def rate_cell(successes, total):
    low, high = wilson(successes, total)
    return f"{100 * successes / total:.0f}% [{low:.0f}, {high:.0f}]" if total else "–"


def table(header, rows):
    lines = ["| " + " | ".join(header) + " |", "|---|" + "---:|" * (len(header) - 1)]
    return "\n".join(lines + ["| " + " | ".join(str(cell) for cell in row) + " |" for row in rows]) + "\n"


def by_group(places, group_of):
    groups = collections.OrderedDict()
    for place in places:
        groups.setdefault(group_of(place), []).append(place)
    return groups


def verdict_rows(groups):
    """One row per group: places, the judgements by verdict, and the rate of 'wrong' among them."""
    rows = []
    for name, members in groups.items():
        sums = {verdict: sum(fractions(place)[verdict] for place in members) for verdict in VERDICTS}
        cells = [f"{sums[verdict]:g}" for verdict in VERDICTS]
        rows.append([name, len(members), *cells, rate_cell(sums["wrong"], len(members))])
    return rows


def agreement_rows(places):
    """One row per automatic category: how often a judgement agrees with it."""
    agrees = {
        "written differently": lambda f: f["practice"],
        "defensible": lambda f: f["defensible"] + f["practice"] + f["expert questionable"],
        "unexplained": lambda f: f["wrong"],
        "right": lambda f: f["practice"],
    }
    means = {
        "written differently": "practice",
        "defensible": "not wrong",
        "unexplained": "wrong",
        "right": "practice",
    }
    rows = []
    drawn_by_verdict = [place for place in places if place["stratum"] in CATEGORY_OF]
    for category, members in by_group(drawn_by_verdict, lambda p: CATEGORY_OF[p["stratum"]]).items():
        weight = sum(place["stratum_share"] for place in members)
        weighted = sum(agrees[category](fractions(place)) * place["stratum_share"] for place in members)
        plain = sum(agrees[category](fractions(place)) for place in members)
        by_share = f"{100 * weighted / weight:.0f}%" if weight else ""
        rows.append([category, means[category], len(members), rate_cell(plain, len(members)), by_share])
    return rows


def earlier_rows(places):
    """One row per verdict of an earlier survey: how this round's judges fall on the same places."""
    judged = [place for place in places if place.get("earlier")]
    return verdict_rows(by_group(sorted(judged, key=lambda p: p["earlier"]), lambda p: p["earlier"]))


def rule(place):
    """Returns the rule that put the place in its group: its equivalence where the sample names it."""
    return place.get("rule", place["kind"])


def judge_agreement(places):
    """Returns how often two judges of a place give the same verdict, and agree on wrong or not."""
    pairs = [
        (p["verdicts"][0]["verdict"], p["verdicts"][1]["verdict"]) for p in places if len(p["verdicts"]) >= 2
    ]
    if not pairs:
        return None
    same = sum(a == b for a, b in pairs)
    same_wrong = sum((a == "wrong") == (b == "wrong") for a, b in pairs)
    wrong_rate = sum((a == "wrong") + (b == "wrong") for a, b in pairs) / (2 * len(pairs))
    chance = wrong_rate**2 + (1 - wrong_rate) ** 2
    kappa = (same_wrong / len(pairs) - chance) / (1 - chance) if chance < 1 else 1.0
    return len(pairs), same, same_wrong, kappa


def estimate(groups):
    """Returns each verdict's share of the music, in points: each stratum's share times its judged rate."""
    totals = dict.fromkeys(VERDICTS, 0.0)
    for members in groups.values():
        share = members[0]["stratum_share"]
        for verdict in VERDICTS:
            totals[verdict] += share * sum(fractions(place)[verdict] for place in members) / len(members)
    return totals


def estimate_rows(places):
    groups = by_group(places, lambda p: p["stratum"])
    point = estimate(groups)
    generator = random.Random(SEED)
    resampled = []
    for _ in range(RESAMPLES):
        drawn = {name: generator.choices(members, k=len(members)) for name, members in groups.items()}
        resampled.append(estimate(drawn))
    rows = []
    for verdict in VERDICTS:
        values = sorted(sample[verdict] for sample in resampled)
        low, high = values[int(0.025 * RESAMPLES)], values[int(0.975 * RESAMPLES) - 1]
        rows.append([verdict, f"{point[verdict]:.1f}", f"[{low:.1f}, {high:.1f}]"])
    return rows


def main():
    places = load(sys.argv[1], sys.argv[2:])
    judgements = sum(len(place["verdicts"]) for place in places)
    print(f"{len(places)} places, {judgements} judgements\n")
    header = ["", "places", *VERDICTS, "judged wrong"]
    print("By stratum\n")
    print(table(header, verdict_rows(by_group(places, lambda p: p["stratum"]))))
    print("By how the automatic verdict was decided\n")
    print(table(header, verdict_rows(by_group(sorted(places, key=rule), rule))))
    print("Agreement of each automatic category with the judgement\n")
    agreement_header = ["category", "agrees when judged", "places", "agreement", "weighted by stratum share"]
    print(table(agreement_header, agreement_rows(places)))
    agreement = judge_agreement(places)
    if agreement:
        pairs, same, same_wrong, kappa = agreement
        print(
            f"Two judges: same verdict on {same} of {pairs} places; same on wrong or not on {same_wrong} (kappa {kappa:.2f})\n"
        )
    hindsight = [place for place in places if any(v.get("hindsight") for v in place["verdicts"])]
    print(
        f"Hindsight: {len(hindsight)} of {len(places)} places had a judge say the expert's label needs later music\n"
    )
    if any(place.get("earlier") for place in places):
        print("By the verdict an earlier survey gave the same place\n")
        print(table(header, earlier_rows(places)))
    if all(place["stratum_share"] > 0 and place["stratum"] in CATEGORY_OF for place in places):
        print("Share of the music by judged verdict, outside the music with an expert's own label (points)\n")
        print(table(["judged", "share", "95% interval"], estimate_rows(places)))


if __name__ == "__main__":
    main()
