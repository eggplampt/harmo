"""Cuts the places into parts of at most SIZE places, keys and chords apart, each written twice as a blind packet
for two judges, with the instructions for its layer.

usage: python3 tools/practical/r65/packets.py PLACES.json TEXT_DIR OUT_DIR [SIZE]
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
    size = int(sys.argv[4]) if len(sys.argv) > 4 else 16
    letters = iter(string.ascii_uppercase)
    for layer, instructions in (("key", "judging_keys.txt"), ("chord", "judging_chords.txt")):
        chosen = [p for p in places if layer in p]
        parts = -(-len(chosen) // size)
        for index in range(parts):
            part = chosen[index::parts]
            letter = next(letters)
            for judge in (1, 2):
                packet = out / f"{letter}{judge}"
                (packet / "text").mkdir(parents=True, exist_ok=True)
                shutil.copy(HERE / instructions, packet / "judging.txt")
                (packet / "PLACES.json").write_text(json.dumps(part, indent=1, ensure_ascii=False) + "\n")
                for place in part:
                    shutil.copy(texts / f"{place['name']}.txt", packet / "text")
                print(f"{packet}: {len(part)} places")


main()
