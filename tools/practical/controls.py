"""Builds the control places: moments that earlier surveys judged, with today's automatic verdict.

usage: uv run tools/practical/controls.py CONTROLS.json

The moments are those of docs/design/chord-survey.md (tools/chord_survey/places.json) and
docs/design/inspection.md (tools/inspection/places.json), each with the verdict given there. The
script asks `harmo practical-sample --at` for the engine's label and its automatic verdict at each
moment, and leaves out the moments where the engine's label is no longer the one that was judged.
It names the rest E001, E002 and so on, in an order that tells nothing about their source, and keeps
the source and the earlier verdict in `source` and `earlier`. `places.py` writes the list a judge
sees from CONTROLS.json, and `score.py` compares the judges' verdicts with the earlier ones.

Set HARMO to the harmo binary and HARMO_DATA to the data directory, as for the other tools.
"""

import hashlib
import json
import os
import pathlib
import subprocess
import sys
import tempfile

SURVEYS = (("tools/chord_survey/places.json", "C"), ("tools/inspection/places.json", "I"))
# Moments of the inspection, which records no label, where the engine's label has changed since.
CHANGED = {"IT02", "IT04"}


def judged_before():
    """Returns the surveys' moments by name, each with the label judged, where it was recorded."""
    moments = {}
    for path, tag in SURVEYS:
        for place in json.loads(pathlib.Path(path).read_text()):
            moments[tag + place["name"]] = place
    return moments


def verdicts_now(moments):
    """Returns today's automatic verdict at each moment, by name."""
    asked = [{"name": name, "piece": m["piece"], "time": m["time"]} for name, m in moments.items()]
    with tempfile.NamedTemporaryFile("w", suffix=".json") as file:
        json.dump(asked, file)
        file.flush()
        command = [os.environ.get("HARMO", "harmo"), "practical-sample", "--set", "tune", "--at", file.name]
        if os.environ.get("HARMO_DATA"):
            command += ["--data", os.environ["HARMO_DATA"]]
        out = subprocess.run(command, check=True, capture_output=True, text=True).stdout
    return {place["name"]: place for place in json.loads(out)}


def is_same_label(before, now):
    """Reports whether the engine's label today is the one that the survey judged."""
    if now["stratum"] == "right":
        return False
    numeral = now["engine"].split(": ", 1)[1].split(" [")[0]
    return before.get("engine", numeral) == numeral


def main():
    moments = judged_before()
    now = verdicts_now(moments)
    kept = [
        {**now[name], "source": name, "earlier": before["verdict"]}
        for name, before in moments.items()
        if name in now and name not in CHANGED and is_same_label(before, now[name])
    ]
    kept.sort(key=lambda place: hashlib.sha256(place["source"].encode()).hexdigest())
    for index, place in enumerate(kept):
        place["name"] = f"E{index + 1:03}"
    pathlib.Path(sys.argv[1]).write_text(json.dumps(kept, indent=1, ensure_ascii=False) + "\n")
    print(f"{len(kept)} places")


main()
