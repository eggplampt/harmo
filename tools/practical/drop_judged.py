"""Copies verdict files without the places that are to be judged again, so new verdicts replace them.

usage: uv run tools/practical/drop_judged.py CHANGED.json OUT_DIR VERDICTS.json [VERDICTS.json ...]

CHANGED.json is the output of `changed.py`. Each VERDICTS.json is copied into OUT_DIR under its own
name, leaving out the verdicts on the places that CHANGED.json lists. Score the copies together with
the new verdicts on those places.
"""

import json
import pathlib
import sys


def main():
    changed = {place["name"] for place in json.loads(pathlib.Path(sys.argv[1]).read_text())}
    out = pathlib.Path(sys.argv[2])
    out.mkdir(parents=True, exist_ok=True)
    for path in map(pathlib.Path, sys.argv[3:]):
        kept = [entry for entry in json.loads(path.read_text()) if entry["name"] not in changed]
        (out / path.name).write_text(json.dumps(kept, indent=1, ensure_ascii=False) + "\n")
        print(f"{path.name}: kept {len(kept)}")


main()
