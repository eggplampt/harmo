"""Brings in the cadence labels and phrase endings that the analyses carry, for measuring cadence detection.

The cadence labels come from DCML's annotation standard, in which annotators label cadences by Caplin's
definitions (PAC, IAC, HC, DC, EC and PC) on the chord where each cadence arrives. When in Rome converts some DCML
tables to RomanText, but RomanText has no cadence labels, so they are read from the DCML tables themselves:
- Mozart's piano sonatas (DCMLab/mozart_piano_sonatas), whose tables When in Rome converted into the main
  analyses of these pieces.
- Beethoven's piano sonatas (DCMLab/beethoven_piano_sonatas), for the first movements of the BPS corpus that
  When in Rome also holds as a DCML conversion (analysis_DCML.txt). That conversion becomes a separate analysis
  file, DCML.json, which carries the cadence labels and is not one of the piece's benchmark analyses.
The ABC tables of Beethoven's string quartets mark phrase endings but no cadences.
The same DCML tables mark phrases with "{" where one begins and "}" where one ends, on the harmony that begins
or ends it.

Two analyses mark phrase endings with "||", a weaker source that gives no cadence type:
- Bach's chorales, whose main analyses (Andrew Jones's) put "||" after the chord under each fermata.
- TAVERN's variations, whose encoders put "||" after the last chord before a phrase's final downbeat,
  so the phrase ends on the chord after the mark.
A "||" between two chords in one position is When in Rome's notation for a pivot chord, and is not counted.

Every harmony record that ends a cadence gets "cadence" (its DCML type), and every one that ends a phrase gets
"phrase_end": true, or "dcml_phrase_end": true when the phrase ending comes from a DCML table. DCML's phrase
endings are kept apart because a DCML analysis's cadence labels are measured on their own. The manifest lists, for each piece, the analysis files that carry them under "cadences".
"""

import csv
import re
import subprocess
from pathlib import Path

DCML_SOURCES = {
    "mozart_piano_sonatas": (
        "https://github.com/DCMLab/mozart_piano_sonatas.git",
        "5337257a5318711e6302cfe85c3f1a6ade3c6271",
    ),
    # The commit that When in Rome's conversions of these tables name.
    "beethoven_piano_sonatas": (
        "https://github.com/DCMLab/beethoven_piano_sonatas.git",
        "f131d6dac8605ae7be9f874637330f0b73d11e2f",
    ),
}
DCML_TABLE_URL = re.compile(
    r"DCMLab/(mozart_piano_sonatas|beethoven_piano_sonatas)/(?:[0-9a-f]{40}/)?harmonies/(\S+)\.tsv"
)
CHORALES = "early-choral-bach-johann-sebastian-chorales-"

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data"


def use_data_directory(path):
    global DATA
    DATA = path


def fetch_dcml_sources():
    """Checks out the harmonies/ folder of each DCML corpus at its pinned commit."""
    for name, (url, commit) in DCML_SOURCES.items():
        target = DATA / "sources" / "DCML" / name
        if (target / ".git").exists():
            continue
        git("clone", "-q", "--filter=blob:none", "--no-checkout", url, str(target))
        git("-C", str(target), "sparse-checkout", "set", "--no-cone", "/harmonies/")
        git("-C", str(target), "checkout", "-q", commit)


def git(*arguments):
    return subprocess.run(["git", *arguments], check=True, capture_output=True, text=True).stdout


def dcml_table(analysis_file):
    """Returns the DCML table that a When in Rome analysis was converted from, if it has one with cadences."""
    header = Path(analysis_file).read_text(encoding="utf-8-sig")[:1000]
    match = DCML_TABLE_URL.search(header)
    if match is None:
        return None
    table = DATA / "sources" / "DCML" / match[1] / "harmonies" / f"{match[2]}.harmonies.tsv"
    if not table.exists():
        table = table.with_name(f"{match[2]}.tsv")
    return table if table.exists() else None


def attach_dcml_cadences(harmonies, table):
    """Marks each harmony on which the table's annotators place a cadence or end a phrase,
    returning how many cadences found no harmony.

    A label is placed on the harmony that begins at its position (measure number and onset), or else on the
    harmony sounding there in the same measure.
    """
    unplaced = 0
    for row in csv.DictReader(table.open(encoding="utf-8"), delimiter="\t"):
        ends_phrase = "}" in (row.get("phraseend") or "")
        if not row.get("cadence") and not ends_phrase:
            continue
        harmony = harmony_at(harmonies, int(row["mn"]), 4 * fraction(row["mn_onset"]))
        if harmony is None:
            unplaced += bool(row.get("cadence"))
            continue
        if row.get("cadence"):
            harmony["cadence"] = row["cadence"]
        if ends_phrase:
            harmony["dcml_phrase_end"] = True
    return unplaced


def harmony_at(harmonies, measure, offset):
    in_measure = [h for h in harmonies if h["measure"] == measure and h["offset"] <= offset + 1e-6]
    exact = [h for h in in_measure if abs(h["offset"] - offset) < 1e-6]
    if exact:
        return exact[0]
    return max(in_measure, key=lambda h: h["offset"], default=None)


def fraction(text):
    numerator, _, denominator = text.partition("/")
    return float(numerator) / float(denominator or 1)


def phrase_end_rule(piece):
    """Returns where a phrase ends relative to a "||" mark in the piece's analyses, or None to ignore the marks."""
    if piece["id"].startswith(CHORALES):
        return "marked"
    if any(name.endswith("-tavern") for name in piece["sets"]):
        return "next"
    return None


def phrase_marks(measure, rns):
    """Returns the indices, within `rns` (the measure's Roman numerals), of the chords followed by "||"."""
    from music21.romanText.rtObjects import RTPhraseBoundary
    from music21.romanText.translate import RomanTextUnprocessedToken

    marks = []
    for token in measure.getElementsByClass(RomanTextUnprocessedToken):
        if not isinstance(token.obj, RTPhraseBoundary):
            continue
        before = [i for i, rn in enumerate(rns) if rn.offset <= token.offset + 1e-6]
        if before and getattr(rns[before[-1]], "pivotChord", None) is None:
            marks.append(before[-1])
    return marks


def mark_phrase_ends(harmonies, marked, rule):
    """Sets "phrase_end" on the harmonies that end phrases, given the indices of those followed by "||"."""
    for index in marked:
        target = index + 1 if rule == "next" and index + 1 < len(harmonies) else index
        harmonies[target]["phrase_end"] = True


def has_labels(harmonies):
    return any("cadence" in h or "phrase_end" in h for h in harmonies)
