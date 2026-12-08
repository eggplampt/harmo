"""Sums the output of `harmo probe-offers` into tables of the alternatives offered.

usage: uv run tools/inspection/offer_sources.py PROBE.jsonl RUN.json

RUN.json is a bench run of the same set, from which the labelled frames are taken.
Each table gives, for each group, the alternatives per labelled frame, the group's share of all
alternatives, its share of the unexplained ones, and the categories within it.
"""

import json
import sys
from collections import Counter, defaultdict

CATEGORIES = ["right", "written differently", "defensible", "unexplained"]


def gap_band(gap):
    for edge in (0.25, 0.5, 1.0):
        if gap < edge:
            return f"< {edge}"
    return "1 to 1.75"


def fit_at_moment(record):
    alternative, first = record["fit"], record["first_fit"]
    if alternative["template"] > first["template"] + 1e-9:
        better = "fits better"
    elif alternative["template"] < first["template"] - 1e-9:
        better = "fits worse"
    else:
        better = "fits as well"
    return better


def engine_fit(record):
    difference = record["fit"]["engine"] - record["first_fit"]["engine"]
    if difference > 0.05:
        return "engine: alternative scores higher at the slice"
    if difference < -0.05:
        return "engine: alternative scores lower at the slice"
    return "engine: about equal at the slice"


def accounts(record):
    fit = record["fit"]
    if fit["outside"] == 0 and fit["missing"] == 0:
        return "every note a chord tone, chord complete"
    if fit["outside"] == 0:
        return "third missing" if fit["third_missing"] else "a chord tone missing, nothing outside"
    return "a note outside the chord"


def relation(record):
    if record["span"] != "same span" and record["neighbour"]:
        return f"segmentation: the first reading's neighbouring chord ({record['span']})"
    detail = f"{record['differs_in']}: {record['relation']}"
    return detail if record["span"] == "same span" else f"{detail} ({record['span']})"


GROUPS = {
    "source": lambda r: r["source"],
    "rank": lambda r: str(r["rank"] + 1),
    "score gap to the best": lambda r: gap_band(r["gap"]),
    "differs in": lambda r: r["differs_in"],
    "relation to the first reading": relation,
    "span against the first reading's": lambda r: r["span"],
    "first reading's category": lambda r: r["first_category"],
    "kind": lambda r: r["kind"],
    "fit at the moment (template)": fit_at_moment,
    "the alternative's chord and the notes": accounts,
    "engine's chord slice rules": engine_fit,
    "template fit x engine": lambda r: f"{fit_at_moment(r)}; {engine_fit(r)}",
    "source x differs in": lambda r: f"{r['source']}; {r['differs_in']}",
}


def main(probe_path, run_path):
    run = json.load(open(run_path))
    pieces = {json.loads(line)["piece"] for line in open(probe_path)}
    labelled = sum(p["practical"]["frames"] for p in run["pieces"] if p["id"] in pieces)
    tables = defaultdict(lambda: defaultdict(Counter))
    totals = Counter()
    for line in open(probe_path):
        record = json.loads(line)
        frames, category = record["frames"], record["category"]
        totals[category] += frames
        for name, group in GROUPS.items():
            tables[name][group(record)][category] += frames
    everything, unexplained = sum(totals.values()), totals["unexplained"]
    print(f"labelled frames {labelled}, alternatives per frame {everything / labelled:.3f}, "
          f"unexplained {100 * unexplained / everything:.1f}%")
    for name, rows in tables.items():
        print(f"\n## {name}\n")
        print("| group | per frame | share | unexplained per frame | share of unexplained | "
              + " | ".join(CATEGORIES) + " |")
        print("|---|---:|---:|---:|---:|" + "---:|" * len(CATEGORIES))
        for group, counts in sorted(rows.items(), key=lambda item: -sum(item[1].values())):
            size = sum(counts.values())
            shares = " | ".join(f"{100 * counts[c] / size:.0f}" for c in CATEGORIES)
            print(f"| {group} | {size / labelled:.3f} | {100 * size / everything:.1f} | "
                  f"{counts['unexplained'] / labelled:.3f} | {100 * counts['unexplained'] / unexplained:.1f} | {shares} |")


if __name__ == "__main__":
    main(*sys.argv[1:3])
