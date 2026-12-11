"""Estimates how many of the offered alternatives judges would call wrong.

usage: uv run tools/practical/estimate_alternatives.py SAMPLE.json BENCH.json VERDICTS.json [...]

SAMPLE.json is a draw of `harmo practical-sample --alternatives`: places drawn from the offered
alternatives (every reading offered after the first) that are written differently, defensible, against a tendency or
unexplained. BENCH.json is a run of `harmo bench --set tune` on the same version of the engine, which
counts the alternatives of each category, those that are an expert's own label included. Each
VERDICTS.json is one judge's list of verdicts, as for score.py.

The alternatives that are an expert's own label are not judged and count as not wrong. For each
judged verdict it prints, with a 95% interval from resampling the places of each category:
- its share of all the alternatives: the sum over categories of the category's share of the
  alternatives times the rate at which the judges gave that verdict there;
- the number of alternatives per frame with that verdict.
"""

import json
import pathlib
import random
import sys

import score

CATEGORY_OF_KIND = (
    ["right"] * 2 + ["written differently"] * 3 + ["defensible"] * 10 + ["tendency"] * 2 + ["unexplained"] * 7
)
STRATUM_PREFIX = "alternative: "


def per_frame_by_category(bench_path):
    """Returns the alternatives per frame of tune in each category, from a bench run."""
    tune = next(s for s in json.loads(pathlib.Path(bench_path).read_text())["sets"] if s["name"] == "tune")
    counts, frames = tune["practical"]["alternatives"], tune["practical"]["frames"]
    per_frame = dict.fromkeys(dict.fromkeys(CATEGORY_OF_KIND), 0.0)
    for kind, count in enumerate(counts):
        per_frame[CATEGORY_OF_KIND[kind]] += count / frames
    return per_frame


def check_shares(groups, per_frame):
    """Warns where the sample's share of a category differs from the bench's: another engine version."""
    for stratum, members in groups.items():
        drawn = members[0]["stratum_share"] / 100
        benched = per_frame[stratum.removeprefix(STRATUM_PREFIX)]
        if abs(drawn - benched) > 0.005 * max(benched, 1e-9):
            print(
                f"warning: {stratum} is {drawn:.4f} per frame in the sample and {benched:.4f} in the bench\n"
            )


def per_frame_estimate(groups, per_frame):
    """Returns the alternatives per frame given each verdict: each category's rate times its share."""
    totals = dict.fromkeys(score.VERDICTS, 0.0)
    for stratum, members in groups.items():
        weight = per_frame[stratum.removeprefix(STRATUM_PREFIX)]
        for verdict in score.VERDICTS:
            totals[verdict] += weight * sum(score.fractions(p)[verdict] for p in members) / len(members)
    return totals


def resampled(groups, per_frame):
    """Returns the per-frame estimates of many resamplings of each category's places."""
    generator = random.Random(score.SEED)
    estimates = []
    for _ in range(score.RESAMPLES):
        drawn = {name: generator.choices(members, k=len(members)) for name, members in groups.items()}
        estimates.append(per_frame_estimate(drawn, per_frame))
    return estimates


def interval(values):
    ordered = sorted(values)
    return ordered[int(0.025 * len(ordered))], ordered[int(0.975 * len(ordered)) - 1]


def estimate_rows(groups, per_frame):
    alternatives = sum(per_frame.values())
    point, spread = per_frame_estimate(groups, per_frame), resampled(groups, per_frame)
    rows = []
    for verdict in score.VERDICTS:
        low, high = interval([estimate[verdict] for estimate in spread])
        share = f"{100 * point[verdict] / alternatives:.1f} [{100 * low / alternatives:.1f}, {100 * high / alternatives:.1f}]"
        rows.append([verdict, share, f"{point[verdict]:.3f} [{low:.3f}, {high:.3f}]"])
    return rows


def main():
    places = score.load(sys.argv[1], sys.argv[3:])
    per_frame = per_frame_by_category(sys.argv[2])
    groups = score.by_group(sorted(places, key=lambda p: p["stratum"]), lambda p: p["stratum"])
    check_shares(groups, per_frame)
    judgements = sum(len(place["verdicts"]) for place in places)
    print(
        f"{len(places)} places, {judgements} judgements; {sum(per_frame.values()):.3f} alternatives per frame\n"
    )
    header = ["", "places", *score.VERDICTS, "judged wrong"]
    print(score.table(header, score.verdict_rows(groups)))
    shares = [
        [name, f"{100 * value / sum(per_frame.values()):.1f}", f"{value:.3f}"]
        for name, value in per_frame.items()
    ]
    print("The alternatives by category, from the bench\n")
    print(score.table(["category", "share of alternatives (%)", "per frame"], shares))
    print(
        "The alternatives by judged verdict, the expert's own labels counted as not wrong (95% intervals)\n"
    )
    print(score.table(["judged", "share of alternatives (%)", "per frame"], estimate_rows(groups, per_frame)))


main()
