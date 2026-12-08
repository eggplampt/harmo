"""Joins samples into one list for judging, under names that tell nothing about their source.

usage: uv run tools/practical/merge.py PREFIX MERGED.json SAMPLE.json [SAMPLE.json ...]

Each SAMPLE.json is an output of `harmo practical-sample`. The places are named PREFIX001, PREFIX002
and so on, in an order that depends only on their piece, time and label, and each keeps the name it
was drawn under in `source`.
"""

import hashlib
import json
import pathlib
import sys


def order(place):
    return hashlib.sha256(f"{place['piece']} {place['time']} {place['engine']}".encode()).hexdigest()


def main():
    prefix, merged = sys.argv[1], pathlib.Path(sys.argv[2])
    places = [place for path in sys.argv[3:] for place in json.loads(pathlib.Path(path).read_text())]
    places.sort(key=order)
    named = [
        {**place, "source": place["name"], "name": f"{prefix}{index + 1:03}"}
        for index, place in enumerate(places)
    ]
    merged.write_text(json.dumps(named, indent=1, ensure_ascii=False) + "\n")
    print(f"{len(named)} places")


main()
