//! Tallies where the oracle probe gains and loses frames, by their distance from the labeled cadences.

use super::frames::FRAME;
use super::metrics::is_exact_match;
use super::oracle::{install, mark_at, mode};
use super::runner::{BenchPiece, EvalConfig, top_frames};
use crate::engine::ruleset::RuleSet;
use crate::engine::search::analyze;
use crate::theory::label::Label;
use rayon::prelude::*;
use std::collections::BTreeMap;

/// Compares the reading ranked first at the end under two rule sets, frame by frame,
/// in its key for the modes that reward a key and in its full reading for the others,
/// and tallies the frames gained and lost by how far they lie from the nearest labeled cadence.
/// For the modes that reward a full reading or a role,
/// frames on the slices the oracle rewards are tallied apart.
pub fn retrospection(
    pieces: &[BenchPiece],
    rules: (&RuleSet, &RuleSet),
    config: &EvalConfig,
) -> BTreeMap<String, i64> {
    let tallies: Vec<BTreeMap<String, i64>> =
        pieces.par_iter().map(|p| compare_piece(p, rules, config)).collect();
    let mut total = BTreeMap::new();
    for (name, count) in tallies.into_iter().flatten() {
        *total.entry(name).or_insert(0) += count;
    }
    total
}

fn compare_piece(
    piece: &BenchPiece,
    rules: (&RuleSet, &RuleSet),
    config: &EvalConfig,
) -> BTreeMap<String, i64> {
    let base = analyze(&piece.slices, rules.0, &config.engine);
    install(piece);
    let probe = analyze(&piece.slices, rules.1, &config.engine);
    let (before, after) = (top_frames(&base, piece), top_frames(&probe, piece));
    let labels = piece.cadence_labels.as_ref().map(|c| c.labels.as_slice()).unwrap_or_default();
    let mut times: Vec<f64> = labels.iter().map(|l| l.time).collect();
    times.sort_by(f64::total_cmp);
    let mut tally = BTreeMap::new();
    for (frame, truth) in piece.analyses[0].1.iter().enumerate() {
        let Some(truth) = truth else { continue };
        let right = |l: &Option<Label>| {
            l.is_some_and(|l| if is_key_mode() { l.key == truth.key } else { is_exact_match(&l, truth) })
        };
        let change = i64::from(right(&after[frame])) - i64::from(right(&before[frame]));
        if change == 0 {
            continue;
        }
        let time = frame as f64 * FRAME;
        let slice = piece.slices.partition_point(|s| s.start <= time + 1e-6).saturating_sub(1);
        let is_rewarded = !is_key_mode() && mark_at(&piece.slices, slice).is_some();
        let since = times.iter().rev().find(|&&c| c <= time + 1e-6).map(|c| time - c);
        let bucket = match times.iter().find(|&&c| c + 1e-6 >= time).map(|c| c - time) {
            _ if is_rewarded => "on a rewarded slice",
            _ if times.is_empty() => "in a piece without cadence labels",
            _ if since.is_some_and(|d| d < 4.0) => "0-4 after",
            None => "after the last cadence",
            Some(d) if d <= 2.0 => "0-2 before",
            Some(d) if d <= 8.0 => "2-8 before",
            Some(d) if d <= 16.0 => "8-16 before",
            Some(_) => "16+ before",
        };
        let name = if change > 0 { "gained" } else { "lost" };
        *tally.entry(format!("{name} {bucket}")).or_insert(0) += 1;
    }
    tally
}

fn is_key_mode() -> bool {
    matches!(mode(), "cadence" | "typed" | "position")
}
