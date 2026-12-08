"""Writes the list of places a judge sees, without the automatic verdicts.

usage: uv run tools/practical/places.py SAMPLE.json PLACES.json

SAMPLE.json is the output of `harmo practical-sample`. PLACES.json keeps each place's name, piece,
time, measure and labels, and leaves out its stratum and kind, so that a judge who reads it cannot
tell which verdict the place was drawn for. `tools/chord_survey/pages.py` and
`viewer/e2e/blindShots.mjs` read PLACES.json to write the viewer pages and take the screenshots.
"""

import json
import pathlib
import sys

SHOWN = ("name", "piece", "time", "measure", "experts", "engine")


def main():
    sample = json.loads(pathlib.Path(sys.argv[1]).read_text())
    places = [{field: place[field] for field in SHOWN} for place in sample]
    pathlib.Path(sys.argv[2]).write_text(json.dumps(places, indent=1, ensure_ascii=False) + "\n")
    print(f"{len(places)} places")


main()
