//! Tallies where the boundary oracle gains and loses frames: under the chords the reading ranked first at the end missed
//! (changes of the analyst's root with no change of the first-ranked reading's root within a sixteenth)
//! or elsewhere, and what the reading ranked first at the end hears under each missed chord once the oracle is on.

use super::metrics::feature_matches;
use super::runner::{BenchPiece, EvalConfig, top_frames};
use crate::engine::ruleset::RuleSet;
use crate::engine::search::analyze;
use crate::theory::label::Label;
use rayon::prelude::*;
use std::collections::BTreeMap;

/// How far apart two changes may lie and still count as the same, in frames (a sixteenth note).
const TOLERANCE_FRAMES: usize = 2;
const ROOT: usize = 4;
const FULL: usize = 5;
const CHORD: usize = 6;

/// Compares the reading ranked first at the end without and with the oracle, frame by frame, and tallies the changes.
pub fn tally(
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
    super::oracle::install(piece);
    let probe = analyze(&piece.slices, rules.1, &config.engine);
    let (before, after) = (top_frames(&base, piece), top_frames(&probe, piece));
    let truth = &piece.analyses[0].1;
    let mut tally = BTreeMap::new();
    let mut add = |name: String| *tally.entry(name).or_insert(0) += 1;
    let (before_changes, after_changes) = (root_changes(&before), root_changes(&after));
    let truth_changes = root_changes(truth);
    let mut under_missed = vec![false; truth.len()];
    for (i, &change) in truth_changes.iter().enumerate() {
        if is_heard(&before_changes, change) {
            continue;
        }
        let end = truth_changes.get(i + 1).copied().unwrap_or(truth.len());
        let is_heard_after = is_heard(&after_changes, change);
        add(format!(
            "missed chords, {} with the oracle",
            if is_heard_after { "heard" } else { "still missed" }
        ));
        for frame in change..end {
            let Some(label) = &truth[frame] else { continue };
            under_missed[frame] = true;
            add(format!(
                "missed-chord frames without the oracle: {}",
                state(before[frame].as_ref(), label, false)
            ));
            add(format!(
                "missed-chord frames with the oracle: {}",
                state(after[frame].as_ref(), label, is_heard_after)
            ));
        }
    }
    for (frame, label) in truth.iter().enumerate() {
        let Some(label) = label else { continue };
        let place = if under_missed[frame] { "under a missed chord" } else { "elsewhere" };
        add(format!("frames {place}"));
        for (feature, name) in [(CHORD, "chord"), (FULL, "full")] {
            let right = |l: &Option<Label>| l.as_ref().is_some_and(|l| feature_matches(l, label)[feature]);
            match (right(&before[frame]), right(&after[frame])) {
                (false, true) => add(format!("{name} gained {place}")),
                (true, false) => add(format!("{name} lost {place}")),
                _ => {}
            }
        }
    }
    for (changes, name) in [(&before_changes, "without"), (&after_changes, "with")] {
        let unmarked = changes.iter().filter(|&&c| !is_heard(&truth_changes, c)).count();
        *tally.entry(format!("top root changes {name} the oracle")).or_insert(0) += changes.len() as i64;
        *tally.entry(format!("top root changes {name} the oracle, unmarked")).or_insert(0) += unmarked as i64;
    }
    tally
}

/// Describes what the reading ranked first at the end with the oracle holds at a frame under a missed chord.
fn state(top: Option<&Label>, truth: &Label, is_heard: bool) -> &'static str {
    let flags = top.map(|l| feature_matches(l, truth));
    let (root, chord) = flags.map_or((false, false), |f| (f[ROOT], f[CHORD]));
    match (is_heard, root, chord) {
        (true, _, true) => "heard, chord right",
        (true, true, false) => "heard, root right, chord wrong",
        (true, false, _) => "heard, root wrong",
        (false, true, _) => "still missed, root right",
        (false, false, _) => "still missed, root wrong",
    }
}

/// Returns the frames at which the root of a sequence of labels changes, between two labeled frames.
fn root_changes(labels: &[Option<Label>]) -> Vec<usize> {
    let is_change = |f: usize| matches!((&labels[f - 1], &labels[f]), (Some(a), Some(b)) if a.root != b.root);
    (1..labels.len()).filter(|&f| is_change(f)).collect()
}

/// Reports whether a list of change frames has one within a sixteenth of `frame`.
fn is_heard(changes: &[usize], frame: usize) -> bool {
    changes.iter().any(|&c| c.abs_diff(frame) <= TOLERANCE_FRAMES)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_change_two_frames_away_is_heard() {
        assert!(is_heard(&[10], 12));
    }

    #[test]
    fn a_change_three_frames_away_is_not_heard() {
        assert!(!is_heard(&[10], 13));
    }
}
