//! An upper-bound probe, not a rule of the analysis: it rewards hypotheses that read the main analyst's key
//! at the moments the analysts mark as cadences, to measure how many frames such evidence could revise
//! if a rule scored it when it is heard. It reads the ground truth, so it is only switched on by
//! `bench --oracle MODE` and is never part of the rule catalog.

use super::frames::FRAME;
use super::runner::{BenchPiece, EvalConfig, top_frames};
use crate::engine::key_contexts::KeySliceContext;
use crate::engine::key_hooks::KeyHook;
use crate::engine::rule::{Hook, Rule, Topic};
use crate::engine::ruleset::RuleSet;
use crate::engine::search::analyze;
use crate::theory::key::Key;
use crate::theory::label::Label;
use rayon::prelude::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub const RULES: &[Rule] = &[Rule {
    id: "probe.oracle_cadence",
    topic: Topic::Key,
    summary: "Probe only: rewards reading the main analyst's key at a slice the analysts mark as a cadence.",
    citations: &[],
    default_weight: 1.0,
    params: &[],
    hooks: &[Hook::Key(KeyHook::Slice(oracle))],
}];

/// Which moments the oracle rewards: `cadence` (labeled cadences and phrase endings),
/// `typed` (labeled cadences of a type only), or `position` (any reading whose own chord there is
/// its tonic, or its dominant at a half cadence or phrase ending: where the cadences are, not their key).
pub static MODE: OnceLock<String> = OnceLock::new();

/// What the oracle knows of a labeled cadence at a slice.
#[derive(Clone, Copy)]
struct Mark {
    key: Key,
    /// A half cadence, or a phrase ending without a type.
    may_be_half: bool,
}

thread_local! {
    /// The marks of each slice of the piece being analyzed on this thread.
    static KEYS: RefCell<(usize, Vec<Option<Mark>>)> = const { RefCell::new((0, Vec::new())) };
}

/// Prepares the oracle for a piece about to be analyzed on this thread, if the oracle is on.
pub fn install(piece: &BenchPiece) {
    let Some(mode) = MODE.get() else { return };
    let mut keys = vec![None; piece.slices.len()];
    if let Some(labels) = &piece.cadence_labels {
        for label in labels.labels.iter().filter(|l| mode != "typed" || l.kind.is_some()) {
            let frame = ((label.time + 1e-6) / FRAME) as usize;
            let Some(Some(truth)) = piece.analyses[0].1.get(frame) else { continue };
            let at = piece.slices.partition_point(|s| s.start <= label.time + 1e-6).saturating_sub(1);
            let may_be_half = label.kind.is_none_or(|k| k == crate::cadence::CadenceKind::Half);
            keys[at] = Some(Mark { key: truth.key, may_be_half });
        }
    }
    KEYS.with(|k| *k.borrow_mut() = (piece.slices.as_ptr() as usize, keys));
}

fn oracle(context: &KeySliceContext, _: &[f64]) -> f32 {
    KEYS.with(|k| {
        let (piece, keys) = &*k.borrow();
        if *piece != context.slices.as_ptr() as usize {
            return 0.0;
        }
        let Some(mark) = keys.get(context.index).copied().flatten() else { return 0.0 };
        let (chord, function) = (context.reading.chord, context.reading.function);
        if MODE.get().is_some_and(|m| m == "position") {
            let is_tonic = function.tonicized.is_none() && chord.root == function.key.tonic;
            let is_dominant = function.tonicized.is_none() && chord.root == function.key.tonic + 1;
            return if is_tonic || (mark.may_be_half && is_dominant) { 1.0 } else { 0.0 };
        }
        if function.key == mark.key { 1.0 } else { 0.0 }
    })
}

/// Compares the top reading's key under two rule sets, frame by frame, on the pieces with cadence labels,
/// and tallies the frames gained and lost by how far before the next labeled cadence they lie.
pub fn retrospection(
    pieces: &[BenchPiece],
    rules: (&RuleSet, &RuleSet),
    config: &EvalConfig,
) -> BTreeMap<String, i64> {
    let tallies: Vec<BTreeMap<String, i64>> = pieces
        .par_iter()
        .filter(|p| p.cadence_labels.is_some())
        .map(|p| compare_piece(p, rules, config))
        .collect();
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
    let mut times: Vec<f64> = piece.cadence_labels.as_ref().unwrap().labels.iter().map(|l| l.time).collect();
    times.sort_by(f64::total_cmp);
    let mut tally = BTreeMap::new();
    for (frame, truth) in piece.analyses[0].1.iter().enumerate() {
        let Some(truth) = truth else { continue };
        let right = |l: &Option<Label>| l.is_some_and(|l| l.key == truth.key);
        let change = i64::from(right(&after[frame])) - i64::from(right(&before[frame]));
        if change == 0 {
            continue;
        }
        let time = frame as f64 * FRAME;
        let since = times.iter().rev().find(|&&c| c <= time + 1e-6).map(|c| time - c);
        let bucket = match times.iter().find(|&&c| c + 1e-6 >= time).map(|c| c - time) {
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
