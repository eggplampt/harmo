//! The `compare-runs` command: where the readings offered in two saved bench runs differ, moment by moment, and
//! whether each difference helped or hurt.

use crate::bench::manifest::Manifest;
use crate::bench::report::{self, RunRecord};
use crate::cli_args::Args;
use crate::compare_runs::frame_effect::GROUPS;
use crate::compare_runs::print::{LEGEND, PieceScores, place_json, print_group, print_summary};
use crate::compare_runs::summary::{Summary, places_of, summarize};
use crate::compare_runs::{Comparison, compare, records_offered_lists};
use crate::score::musicxml::read_score;
use rayon::prelude::*;
use std::collections::{BTreeSet, HashMap};
use std::path::Path;

const USAGE: &str =
    "compare-runs needs the run before the change, and the run after it (runs/latest.json by default)";
/// The places printed in each group when `--limit` is not given.
const DEFAULT_LIMIT: usize = 10;

pub fn run(args: &Args) -> Result<(), String> {
    let before_path = args.positional(0).ok_or(USAGE)?;
    let after_path = args.positional(1).unwrap_or("runs/latest.json");
    let (before, after) = (report::load(Path::new(before_path))?, report::load(Path::new(after_path))?);
    for (path, run) in [(before_path, &before), (after_path, &after)] {
        if !records_offered_lists(run) {
            return Err(format!(
                "{path} does not record the readings offered at each moment, which runs saved by older versions \
                 of harmo bench lack: run harmo bench again with the engine it measured to make one that does"
            ));
        }
    }
    let comparison = compare(&before, &after, args.value("piece"))?;
    let manifest = Manifest::load(Path::new(args.value("data").unwrap_or("data")))?;
    let sets_of: HashMap<String, Vec<String>> =
        manifest.pieces.iter().map(|piece| (piece.id.clone(), piece.sets.clone())).collect();
    let set_names: Vec<String> =
        after.sets.iter().map(|set| set.name.clone()).filter(|n| n != "all").collect();
    let summary = summarize(&comparison, &set_names, &sets_of);
    let default_limit = if args.has("json") { usize::MAX } else { DEFAULT_LIMIT };
    let limit = args.number("limit")?.map_or(default_limit, |limit| limit as usize);
    let scores = piece_scores(&manifest, &comparison, limit);
    if args.has("json") {
        print_json(&comparison, &summary, limit, &scores);
    } else {
        print_header((before_path, &before), (after_path, &after), &comparison, &summary);
        print_summary(&summary);
        for group in GROUPS {
            print_group(group, &places_of(&comparison, group), limit, &scores);
        }
    }
    Ok(())
}

fn print_header(
    before: (&str, &RunRecord),
    after: (&str, &RunRecord),
    comparison: &Comparison,
    summary: &Summary,
) {
    println!("before: {} ({}), after: {} ({})", before.0, before.1.label, after.0, after.1.label);
    let lag = after.1.settings.get("settled_lag").map_or("?".to_string(), |lag| lag.to_string());
    let (all, pieces) = (&summary.all, comparison.paired_frames.len());
    println!(
        "readings offered {lag} quarter notes after each moment, at {} labelled frames of {pieces} pieces",
        all.labelled
    );
    let differing: usize = all.frames.iter().sum();
    let places: usize = all.places.iter().sum();
    println!("they differ at {differing} frames ({:.2}%), in {places} places", all.share(differing));
    if comparison.unpaired_pieces > 0 {
        println!("{} pieces are in only one of the runs and are left out", comparison.unpaired_pieces);
    }
    let changed: Vec<&String> = after
        .1
        .settings
        .iter()
        .filter(|(name, value)| before.1.settings.get(*name) != Some(value))
        .map(|(n, _)| n)
        .collect();
    if !changed.is_empty() {
        println!(
            "settings that differ: {}",
            changed.iter().map(|n| n.as_str()).collect::<Vec<_>>().join(", ")
        );
    }
    println!("{LEGEND}");
    println!(
        "a frame is helped if every effect is good, hurt if every effect is bad, mixed if some are each, and \
neutral if the readings changed without changing a verdict counted; a place is its frames"
    );
}

/// Prints one JSON object per place, largest first within each group, then the summary.
fn print_json(comparison: &Comparison, summary: &Summary, limit: usize, scores: &PieceScores) {
    for group in GROUPS {
        for place in places_of(comparison, group).into_iter().take(limit) {
            println!("{}", place_json(place, scores));
        }
    }
    println!("{}", serde_json::json!({ "summary": summary }));
}

/// Reads the scores of the pieces whose places will be printed, for their measure numbers.
fn piece_scores(manifest: &Manifest, comparison: &Comparison, limit: usize) -> PieceScores {
    let shown = GROUPS.iter().flat_map(|group| places_of(comparison, *group).into_iter().take(limit));
    let pieces: BTreeSet<&str> = shown.map(|place| place.piece.as_str()).collect();
    let entries: Vec<_> = manifest.pieces.iter().filter(|entry| pieces.contains(entry.id.as_str())).collect();
    entries
        .par_iter()
        .filter_map(|entry| {
            let path = manifest.root.join(&entry.score);
            let score = read_score(&path).ok()?;
            Some((entry.id.clone(), (path.display().to_string(), score.measures)))
        })
        .collect()
}
