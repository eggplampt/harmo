"""Writes each place of a list as text for a judge: the labels, the notes and the readings offered.

usage: uv run tools/practical/texts.py PLACES.json WORK_DIR TEXT_DIR

PLACES.json is the list that `places.py` writes. For each place NAME it writes TEXT_DIR/NAME.txt
from `tools/inspection/place.py`, which keeps its analyses in WORK_DIR.
"""

import json
import pathlib
import subprocess
import sys


def main():
    places = json.loads(pathlib.Path(sys.argv[1]).read_text())
    work, texts = sys.argv[2], pathlib.Path(sys.argv[3])
    texts.mkdir(parents=True, exist_ok=True)
    for place in places:
        command = ["python3", "tools/inspection/place.py", work, place["piece"], str(place["time"])]
        view = subprocess.run(command, check=True, capture_output=True, text=True).stdout
        head = (
            f"{place['name']}: {place['piece']}, measure {place['measure']}, time {place['time']}\n"
            f"expert(s): {' | '.join(place['experts'])}\nengine (final reading): {place['engine']}\n\n"
        )
        (texts / f"{place['name']}.txt").write_text(head + view)
    print(f"{len(places)} places")


main()
