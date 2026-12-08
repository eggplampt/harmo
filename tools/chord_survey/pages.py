"""Writes a viewer page with the expert lanes for each piece of a list of places.

usage: uv run tools/chord_survey/pages.py PLACES.json PAGES_DIR

The pages load Verovio from PAGES_DIR/verovio-toolkit-wasm.js, so put a copy of that file there
(see "view" in docs/commands.md). `viewer/e2e/placeShots.mjs` takes the screenshots from them.
"""

import json
import pathlib
import subprocess
import sys

import survey


def main():
    places, pages = json.loads(pathlib.Path(sys.argv[1]).read_text()), pathlib.Path(sys.argv[2])
    pages.mkdir(parents=True, exist_ok=True)
    manifest = json.loads((survey.DATA / "manifest.json").read_text())
    scores = {entry["id"]: entry["score"] for entry in manifest}
    for piece in sorted({place["piece"] for place in places}):
        page = pages / f"{piece}.html"
        if not page.exists():
            command = [survey.HARMO, "view", str(survey.DATA / scores[piece]), "--expert"]
            subprocess.run([*command, "--verovio", "verovio-toolkit-wasm.js", "--out", str(page)], check=True)
        print(piece)


main()
