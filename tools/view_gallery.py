"""Writes viewer pages for a selection of pieces and an index page that lists them.

usage: uv run tools/view_gallery.py HARMO_BINARY DATA_DIR OUT_DIR

The pages go to OUT_DIR/pieces and load Verovio from OUT_DIR/verovio-toolkit-wasm.js,
so put a copy of that file there (see "view" in docs/commands.md).
"""

import html
import json
import pathlib
import subprocess
import sys

PIECES = [
    ("early-choral-bach-johann-sebastian-chorales-001", "Bach", "Chorale no. 1"),
    ("early-choral-bach-johann-sebastian-chorales-010", "Bach", "Chorale no. 10"),
    (
        "keyboard-other-bach-johann-sebastian-the-well-tempered-clavier-i-01",
        "Bach",
        "Well-Tempered Clavier I, Prelude in C",
    ),
    ("early-choral-monteverdi-claudio-madrigals-book-3-01", "Monteverdi", "Madrigals, Book 3 no. 1"),
    ("variations-and-grounds-purcell-henry-chacony-z730", "Purcell", "Chacony, Z. 730"),
    ("piano-sonatas-mozart-wolfgang-amadeus-k279-1", "Mozart", "Sonata K. 279, i"),
    ("piano-sonatas-mozart-wolfgang-amadeus-k331-1", "Mozart", "Sonata K. 331, i"),
    ("piano-sonatas-mozart-wolfgang-amadeus-k545-1", "Mozart", "Sonata K. 545, i"),
    ("quartets-haydn-franz-joseph-op20-no1-1", "Haydn", "String Quartet Op. 20 no. 1, i"),
    ("quartets-beethoven-ludwig-van-op018-no1-1", "Beethoven", "String Quartet Op. 18 no. 1, i"),
    (
        "openscore-liedercorpus-schubert-franz-winterreise-d-911-01-gute-nacht",
        "Schubert",
        "Winterreise: Gute Nacht",
    ),
    (
        "openscore-liedercorpus-schubert-franz-winterreise-d-911-05-der-lindenbaum",
        "Schubert",
        "Winterreise: Der Lindenbaum",
    ),
    ("openscore-liedercorpus-hensel-fanny-mendelssohn-3-lieder-1-sehnsucht", "Fanny Hensel", "Sehnsucht"),
    (
        "openscore-liedercorpus-schumann-clara-6-lieder-op-13-1-ich-stand-in-dunklen-traumen",
        "Clara Schumann",
        "Ich stand in dunklen Träumen, Op. 13 no. 1",
    ),
    ("keyboard-other-chopin-frederic-preludes-op-28-20", "Chopin", "Prelude Op. 28 no. 20"),
    (
        "openscore-liedercorpus-brahms-johannes-marienlieder-op-22-1-der-englische-gruss",
        "Brahms",
        "Marienlieder Op. 22 no. 1",
    ),
]

INDEX = """<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>harmo: pieces to view</title>
<style>
body{{font:16px/1.6 system-ui,sans-serif;max-width:640px;margin:40px auto;padding:0 20px;
color:#1f2328;background:#fbfaf7}}
a{{color:#1d4ed8;text-decoration:none}}a:hover{{text-decoration:underline}}li{{margin:6px 0}}
p{{color:#6b7280}}
@media (prefers-color-scheme:dark){{body{{background:#16181c;color:#e6e8eb}}a{{color:#7aa5ff}}
p{{color:#9aa1ab}}}}
</style></head>
<body><h1>harmo: the analysis along the score</h1>
<p>Each page shows the engine's harmonic analyses under the score, and what a listener would hold
at each moment. The tinted rows are the expert analyses of the piece, with a mark wherever the reading the engine
ranks first differs. Play sounds the score. Press <kbd>?</kbd> on a page for the keys.</p>
<ul>
{rows}
</ul></body></html>
"""


def view_command(harmo: str, data: pathlib.Path, score: str) -> list[str]:
    """Returns the command that writes a page for a score of the corpus, with its expert analyses."""
    command = [harmo, "view", str(data / score), "--expert", "--data", str(data)]
    return [*command, "--verovio", "../verovio-toolkit-wasm.js"]


def write_page(view: list[str], page: pathlib.Path, title: str) -> str | None:
    """Writes one piece's page and returns the end of harmo's error output if it failed."""
    command = [*view, "--out", str(page), "--title", title]
    result = subprocess.run(command, check=False, capture_output=True, text=True)
    return None if result.returncode == 0 else result.stderr[-300:]


def main() -> None:
    harmo, data, out = sys.argv[1], pathlib.Path(sys.argv[2]), pathlib.Path(sys.argv[3])
    manifest = {entry["id"]: entry for entry in json.loads((data / "manifest.json").read_text())}
    (out / "pieces").mkdir(parents=True, exist_ok=True)
    rows = []
    for piece, composer, title in PIECES:
        entry = manifest.get(piece)
        if not entry:
            print("missing", piece)
            continue
        page = out / "pieces" / f"{piece}.html"
        error = write_page(view_command(harmo, data, entry["score"]), page, f"{composer}: {title}")
        if error:
            print("failed", piece, error)
            continue
        print("ok", piece)
        link = f'<a href="pieces/{html.escape(piece)}.html"><b>{html.escape(composer)}</b>'
        rows.append(f"<li>{link} — {html.escape(title)}</a></li>")
    (out / "index.html").write_text(INDEX.format(rows="\n".join(rows)))


if __name__ == "__main__":
    main()
