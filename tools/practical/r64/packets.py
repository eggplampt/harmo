"""Cuts the places into PARTS parts, each written twice as a blind packet for two judges.

usage: python3 tools/practical/r64/packets.py PLACES.json TEXT_DIR OUT_DIR [PARTS]
"""

import json
import pathlib
import shutil
import string
import sys

HERE = pathlib.Path(__file__).parent


def main():
    places = sorted(json.loads(pathlib.Path(sys.argv[1]).read_text()), key=lambda p: p["name"])
    texts, out = pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3])
    parts = int(sys.argv[4]) if len(sys.argv) > 4 else 4
    size = -(-len(places) // parts)
    for index in range(parts):
        part = places[index * size : (index + 1) * size]
        for judge in (1, 2):
            packet = out / f"{string.ascii_uppercase[index]}{judge}"
            (packet / "text").mkdir(parents=True, exist_ok=True)
            shutil.copy(HERE / "judging.txt", packet / "judging.txt")
            (packet / "PLACES.json").write_text(json.dumps(part, indent=1, ensure_ascii=False) + "\n")
            for place in part:
                shutil.copy(texts / f"{place['name']}.txt", packet / "text")
            print(f"{packet}: {len(part)} places")


main()
