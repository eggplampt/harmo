"""Writes each place of a list as text for a judge: the labels, the notes and the readings offered.

usage: uv run tools/practical/texts.py [--no-engine] PLACES.json WORK_DIR TEXT_DIR

PLACES.json is the list that `places.py` writes. For each place NAME it writes TEXT_DIR/NAME.txt
from `tools/inspection/place.py`, which keeps its analyses in WORK_DIR. With --no-engine the text
leaves out the engine's view: its labels, the readings it offered and what it held.
"""

import json
import pathlib
import subprocess
import sys


def main():
    flags = [arg for arg in sys.argv[1:] if arg == "--no-engine"]
    args = [arg for arg in sys.argv[1:] if arg not in flags]
    places = json.loads(pathlib.Path(args[0]).read_text())
    work, texts = args[1], pathlib.Path(args[2])
    texts.mkdir(parents=True, exist_ok=True)
    for place in places:
        command = ["python3", "tools/inspection/place.py", work, place["piece"], str(place["time"]), *flags]
        view = subprocess.run(command, check=True, capture_output=True, text=True).stdout
        head = (
            f"{place['name']}: {place['piece']}, measure {place['measure']}, time {place['time']}\n"
            f"expert(s): {' | '.join(place['experts'])}\nlabel to judge: {place['engine']}\n\n"
        )
        (texts / f"{place['name']}.txt").write_text(head + view)
    print(f"{len(places)} places")


main()
