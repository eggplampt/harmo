"""Shared by the inspection tools: where harmo and the corpus are, and the labels `harmo inspect` prints.

The tools read two environment variables: HARMO, the harmo binary (default target/release/harmo),
and HARMO_DATA, the corpus directory (default data). Each takes a work directory, where it keeps
what it has already computed.
"""

import json
import os
import pathlib
import re
import subprocess
import tempfile

HARMO = os.environ.get("HARMO", "target/release/harmo")
DATA = pathlib.Path(os.environ.get("HARMO_DATA", "data"))
ROW = re.compile(r"^m(\S+)\s+([\d.]+)\s+(.*)$")
# The two labels of a row, before the `|` after which `inspect` gives the readings offered.
LABELS = re.compile(r"^(≠ )?\s*(\S+): (\S+) \[(.+?)\]\s+(\S+): (\S+) \[(.+?)\]\s*(?:\|.*)?$")


def manifest():
    """Returns the corpus manifest as a mapping from piece id to its entry."""
    return {piece["id"]: piece for piece in json.loads((DATA / "manifest.json").read_text())}


def tune_pieces(pieces):
    """Returns the ids of the pieces of `tune` that have a main analysis."""
    return [pid for pid, piece in pieces.items() if "tune" in piece["sets"] and "main" in piece["analyses"]]


def inspect_text(work, pid, analyst="main"):
    """Returns what `harmo inspect` prints for a piece, running it once and keeping the result."""
    cached = pathlib.Path(work) / "inspect" / f"{pid}.{analyst}.txt"
    if not cached.exists():
        cached.parent.mkdir(parents=True, exist_ok=True)
        args = [HARMO, "inspect", pid, "--data", str(DATA)]
        args += [] if analyst == "main" else ["--analyst", analyst]
        cached.write_text(subprocess.run(args, check=False, capture_output=True, text=True).stdout)
    return cached.read_text()


def rows(work, pid, analyst="main"):
    """Returns the rows of `harmo inspect`: where each begins, with the expert's label and the label ranked first.

    A row is a dict with `measure`, `time` (quarter notes), `differs`, `length` (to the next row;
    the last row counts as one quarter note), and `expert` and `engine` (the label ranked first),
    each a dict with `key`, `figure` and `chord`.
    Both are None where either side has no label, which `inspect` does not compare.
    """
    found = []
    for line in inspect_text(work, pid, analyst).splitlines():
        match = ROW.match(line)
        if match:
            measure, time, rest = match.groups()
            found.append(dict(measure=measure, time=float(time), **labels_of(rest)))
    for row, following in zip(found, found[1:] + [None]):
        row["length"] = following["time"] - row["time"] if following else 1.0
    return found


def labels_of(rest):
    """Reads the two labels of a row of `harmo inspect` and whether it marks them as different."""
    match = LABELS.match(rest)
    if not match:
        return {"differs": False, "expert": None, "engine": None}
    differs, *labels = match.groups()
    expert, engine = (dict(zip(("key", "figure", "chord"), labels[i : i + 3])) for i in (0, 3))
    return {"differs": bool(differs), "expert": expert, "engine": engine}


def labelled_rows(work, pid, analyst="main"):
    """Returns the rows where both the expert and the reading ranked first have a label."""
    return [row for row in rows(work, pid, analyst) if row["expert"]]


def analysis(pid, pieces):
    """Runs `harmo analyze --json` on a piece and returns the document."""
    score = DATA / pieces[pid]["score"]
    return json.loads(
        subprocess.run([HARMO, "analyze", str(score), "--json"], capture_output=True, check=True).stdout
    )


def differences(work, pid, pieces, analyst="main"):
    """Returns the differences that `harmo view --expert` marks under an analyst's labels, running it once.

    Each is a dict with `start` and `end` (quarter notes), `verdict`, `reason` and `acceptable_offered`,
    as docs/commands.md describes the page's expert document.
    """
    cached = pathlib.Path(work) / "expert" / f"{pid}.json"
    if not cached.exists():
        cached.parent.mkdir(parents=True, exist_ok=True)
        with tempfile.TemporaryDirectory() as folder:
            page = pathlib.Path(folder) / "page.html"
            command = [HARMO, "view", str(DATA / pieces[pid]["score"]), "--expert", "--data", str(DATA)]
            command += ["--out", str(page)]
            subprocess.run(command, check=True, capture_output=True)
            document = re.search(r'id="harmo-expert"[^>]*>(.*?)</script>', page.read_text(), re.DOTALL)
            cached.write_text(document.group(1))
    analysts = json.loads(cached.read_text())["analysts"]
    return next(found["differences"] for found in analysts if found["name"] == analyst)


def difference_at(found, time):
    """Returns the difference that covers a time, or None."""
    return next((difference for difference in found if difference["start"] <= time < difference["end"]), None)


def segments(work, pid, pieces):
    """Returns the spans of `harmo analyze --json` for a piece, with their offered readings, running it once."""
    cached = pathlib.Path(work) / "analyze" / f"{pid}.json"
    if not cached.exists():
        cached.parent.mkdir(parents=True, exist_ok=True)
        cached.write_text(json.dumps(analysis(pid, pieces)["segments"]))
    return json.loads(cached.read_text())


def span_at(spans, time):
    """Returns the span that covers a time, or None."""
    return next((span for span in reversed(spans) if span["start"] <= time < span["end"]), None)


def label(reading):
    """Writes a reading as `inspect` does, such as `C: V7`."""
    return f"{reading['key']}: {reading['figure']}" if reading else None


def reading_at(spans, time):
    """Returns the reading of the span that covers a time, or None."""
    span = span_at(spans, time)
    return span and span["reading"]
