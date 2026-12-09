"""Builds the blind packets that judges receive for a sample of places, two judges to each place.

usage: uv run tools/practical/packets.py SAMPLE.json OUT_DIR [PARTS]

SAMPLE.json is the output of `harmo practical-sample`, or of `merge.py` or `changed.py`, with names
that tell nothing about the stratum. The places are cut, in the order of their names, into PARTS
parts (2 by default) of about equal size, named A, B and so on. Each part goes to two judges, so
OUT_DIR gets the packets A1, A2, B1, B2, ..., each a directory with:
- judging.txt, the instructions;
- PLACES.json, the part's places without their automatic verdicts (see places.py);
- text/NAME.txt for each place (see texts.py);
- shots/NAME-final.png and shots/NAME-moment.png, when HARMO_BROWSER names a browser.

What the packets are made from is kept in OUT_DIR/build: the viewer pages, the analyses and all
the texts and screenshots. Run it from the root of the repository, with HARMO and HARMO_DATA set as
tools/chord_survey/survey.py describes; the screenshots need viewer/node_modules.
"""

import json
import os
import pathlib
import shutil
import string
import subprocess
import sys

HERE = pathlib.Path(__file__).parent
VEROVIO = pathlib.Path("viewer/node_modules/verovio/dist/verovio-toolkit-wasm.js")
JUDGES_PER_PLACE = 2


def build(sample, build_dir):
    """Writes the places, viewer pages, texts and screenshots of the whole sample into build_dir."""
    places = build_dir / "places.json"
    run("tools/practical/places.py", sample, places)
    run("tools/chord_survey/pages.py", places, build_dir / "pages")
    shutil.copy(VEROVIO, build_dir / "pages")
    run("tools/practical/texts.py", places, build_dir / "work", build_dir / "text")
    if os.environ.get("HARMO_BROWSER"):
        shots = [
            "node",
            "e2e/blindShots.mjs",
            *(str(p.resolve()) for p in (places, build_dir / "pages", build_dir / "shots")),
        ]
        subprocess.run(shots, check=True, cwd="viewer")
    else:
        print("HARMO_BROWSER is not set: the packets have no screenshots")
    return json.loads(places.read_text())


def run(script, *paths):
    subprocess.run(["uv", "run", script, *(str(path) for path in paths)], check=True)


def write_packet(packet, part, build_dir):
    """Writes one judge's packet: the instructions, the part's places, their texts and screenshots."""
    (packet / "text").mkdir(parents=True, exist_ok=True)
    (packet / "shots").mkdir(exist_ok=True)
    shutil.copy(HERE / "judging.txt", packet / "judging.txt")
    (packet / "PLACES.json").write_text(json.dumps(part, indent=1, ensure_ascii=False) + "\n")
    for place in part:
        shutil.copy(build_dir / "text" / f"{place['name']}.txt", packet / "text")
        for shot in (build_dir / "shots").glob(f"{place['name']}-*.png"):
            shutil.copy(shot, packet / "shots")


def main():
    sample, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
    parts = int(sys.argv[3]) if len(sys.argv) > 3 else 2
    places = sorted(build(sample, out / "build"), key=lambda place: place["name"])
    size = -(-len(places) // parts)
    for index in range(parts):
        part = places[index * size : (index + 1) * size]
        for judge in range(1, JUDGES_PER_PLACE + 1):
            packet = out / f"{string.ascii_uppercase[index]}{judge}"
            write_packet(packet, part, out / "build")
            print(f"{packet}: {len(part)} places, {part[0]['name']} to {part[-1]['name']}")


main()
