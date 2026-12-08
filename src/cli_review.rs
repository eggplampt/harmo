//! The `review` command: writes a blind review sheet, or scores a judge's verdicts on one.

use crate::bench::runner::{BenchPiece, EvalConfig, top_frames};
use crate::cli_args::Args;
use crate::diagnose::piece_errors::describe;
use crate::engine::ruleset::RuleSet;
use crate::engine::search::analyze;
use crate::review::candidates::{Candidate, Source, candidates, frame_time};
use crate::review::sample::{Chosen, DEFAULT_COUNTS, choose};
use crate::review::score::{KeyEntry, Verdict, agreement, tally};
use crate::review::sheet::{INSTRUCTIONS, position, render_item};
use crate::theory::label::Label;
use rayon::prelude::*;
use std::path::Path;

const SHEET: &str = "sheet.txt";
const KEY: &str = "key.json";

/// Writes `sheet.txt` and `key.json` into the directory `--out`,
/// with `--seed N` choosing the items and `--items N` scaling how many there are.
pub fn write(args: &Args, pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Result<(), String> {
    let out = Path::new(args.value("out").ok_or("review needs --out DIR")?);
    let seed = args.number("seed")?.unwrap_or(1.0) as u64;
    let top = |piece: &BenchPiece| top_frames(&analyze(&piece.slices, rules, &config.engine), piece);
    let found: Vec<Vec<Candidate>> =
        pieces.par_iter().map(|piece| candidates(piece, &top(piece), config)).collect();
    let chosen = choose(&found, &counts(args)?, seed);
    let item = |(index, chosen): (usize, &Chosen)| {
        format!("=== Item {} ===\n{}", index + 1, render_item(&pieces[chosen.piece], chosen.candidate))
    };
    let items: Vec<String> = chosen.iter().enumerate().map(item).collect();
    let key: Vec<KeyEntry> = chosen.iter().enumerate().map(|(i, c)| key_entry(i + 1, pieces, c)).collect();
    let save = |name: &str, text: String| std::fs::write(out.join(name), text).map_err(|e| e.to_string());
    std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
    save(SHEET, format!("{INSTRUCTIONS}\n{}", items.join("\n")))?;
    save(KEY, serde_json::to_string_pretty(&key).map_err(|e| e.to_string())?)?;
    println!("wrote {} items to {}", key.len(), out.display());
    Ok(())
}

/// Returns the default counts scaled so that the sheet holds about `--items` items.
fn counts(args: &Args) -> Result<Vec<(Source, usize)>, String> {
    let total: usize = DEFAULT_COUNTS.iter().map(|(_, n)| n).sum();
    let scale = args.number("items")?.map_or(1.0, |items| items / total as f64);
    Ok(DEFAULT_COUNTS.iter().map(|&(source, n)| (source, (n as f64 * scale).round() as usize)).collect())
}

fn key_entry(id: usize, pieces: &[BenchPiece], chosen: &Chosen) -> KeyEntry {
    let (piece, candidate) = (&pieces[chosen.piece], chosen.candidate);
    let label_at =
        |labels: &[Option<Label>]| describe(labels.get(candidate.start).copied().flatten().as_ref());
    KeyEntry {
        id,
        source: candidate.source.name().to_string(),
        piece: piece.id.clone(),
        place: position(piece, frame_time(candidate.start)),
        quarters: frame_time(candidate.end - candidate.start),
        judged: label_at(&candidate.shown),
        analysts: piece.analyses.iter().map(|(_, labels)| label_at(labels)).collect(),
    }
}

/// Prints, for each file of verdicts given, the readings accepted by source,
/// and how often the first two judges agree.
pub fn score(args: &Args) -> Result<(), String> {
    let directory = Path::new(args.value("score").ok_or("review --score needs the sheet's directory")?);
    let key: Vec<KeyEntry> = read_json(&directory.join(KEY))?;
    let files = args.values("verdicts");
    let judges: Vec<Vec<Verdict>> =
        files.iter().map(|f| read_json(Path::new(f))).collect::<Result<_, _>>()?;
    for (file, verdicts) in files.iter().zip(&judges) {
        println!("{file}");
        for (source, count) in tally(&key, verdicts) {
            let share = 100.0 * count.accepted as f64 / count.judged.max(1) as f64;
            println!("  {source:<46} accepted {:>3} of {:>3} ({share:.0}%)", count.accepted, count.judged);
        }
    }
    if let [first, second, ..] = judges.as_slice() {
        let (same, both) = agreement(first, second);
        println!("the first two judges agree on {same} of {both} items");
    }
    Ok(())
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}
