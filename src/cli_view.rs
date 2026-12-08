//! The `view` command: writes a page that shows a score with its analysis.

use crate::cli_analyze::analyze_score;
use crate::cli_args::Args;
use crate::score::musicxml::{is_compressed, parse_musicxml, read_musicxml_text};
use crate::view::outline::{outline, title_of};
use crate::view::page::{EmbeddedScore, default_verovio_url, render_page};
use crate::view::tempo::tempos_of;
use std::path::Path;

pub fn run(args: &Args) -> Result<(), String> {
    let path = Path::new(args.positional(0).ok_or("view needs a score path")?);
    let out = args.value("out").ok_or("view needs --out PAGE.html")?;
    let text = read_musicxml_text(path)?;
    let score = parse_musicxml(&text)?;
    let analysis = analyze_score(args, &score)?;
    let title =
        args.value("title").map(String::from).or_else(|| title_of(&text)).unwrap_or_else(|| file_stem(path));
    let outline = outline(&score, title, tempos_of(&text, &score.measures));
    let compressed = is_compressed(path);
    let bytes = if compressed { read_bytes(path)? } else { text.into_bytes() };
    let embedded = EmbeddedScore { bytes: &bytes, is_compressed: compressed };
    let verovio = args.value("verovio").map(String::from).unwrap_or_else(default_verovio_url);
    let page = render_page(&analysis, &outline, &embedded, &verovio)?;
    std::fs::write(out, page).map_err(|e| format!("{out}: {e}"))
}

fn read_bytes(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn file_stem(path: &Path) -> String {
    path.file_stem().map(|stem| stem.to_string_lossy().into_owned()).unwrap_or_default()
}
