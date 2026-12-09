//! Round 17 probe: what the reading ranked first at the end would score if each slice of a segment took the bass
//! decided from the notes heard up to two quarter notes after it, rather than the segment's final bass.
//! Not part of the benchmark.

use super::metrics::is_exact_match;
use super::probe_bass::corpus_of;
use super::runner::{BenchPiece, EvalConfig, lagged_slice};
use crate::diagnose::disagreement_class::{DisagreementClass, classify_disagreement};
use crate::diagnose::piece_context::PieceContext;
use crate::engine::hypothesis::HypothesisId;
use crate::engine::model::ChordHypothesisId;
use crate::engine::path::settled_segments;
use crate::engine::ruleset::RuleSet;
use crate::engine::search::Analysis;
use crate::theory::label::Label;
use rayon::prelude::*;
use std::collections::BTreeMap;

/// Frame counts by corpus and by change: "turned right (credited)", "turned right (uncredited)",
/// "turned wrong (still credited)", "turned wrong (uncredited)", and on disagreement frames "matched an analyst" and "lost a match".
pub type Counts = BTreeMap<(String, &'static str), usize>;

pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Counts {
    let counted = pieces.par_iter().map(|p| probe_piece(p, rules, config));
    counted.reduce(Counts::new, |mut all, counts| {
        counts.into_iter().for_each(|(key, n)| *all.entry(key).or_default() += n);
        all
    })
}

fn probe_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> Counts {
    let context = PieceContext::new(piece, rules, config);
    let heard = heard_frames(&context, config.offer_lag);
    let view = piece.expert_view(0, config.judging());
    let mut counts = Counts::new();
    let mut add = |class: &'static str| {
        for corpus in ["all".to_string(), corpus_of(piece)] {
            *counts.entry((corpus, class)).or_default() += 1;
        }
    };
    for (frame, expert) in context.main_frames().iter().enumerate() {
        let (Some(expert), Some(top), Some(now)) = (expert, context.top[frame], heard[frame]) else {
            continue;
        };
        let other = piece.analyses.get(1).and_then(|(_, labels)| labels[frame]);
        if let Some(other) =
            other.filter(|o| classify_disagreement(expert, o) == DisagreementClass::Inversion)
        {
            let matches = |l: &Label| same_chord(l, expert) || same_chord(l, &other);
            match (matches(&top), matches(&now)) {
                (false, true) => add("disagreement: matched an analyst"),
                (true, false) => add("disagreement: lost a match"),
                _ => {}
            }
        }
        if context.is_disagreement(frame) || !same_but_inversion(expert, &top) {
            continue;
        }
        match (is_exact_match(&top, expert), is_exact_match(&now, expert)) {
            (false, true) if view.credit(&top, frame).is_some() => add("turned right (credited)"),
            (false, true) => add("turned right (uncredited)"),
            (true, false) if view.credit(&now, frame).is_some() => add("turned wrong (still credited)"),
            (true, false) => add("turned wrong (uncredited)"),
            _ => {}
        }
    }
    counts
}

/// Returns, for each frame, the first-ranked reading's label with the bass its segment had decided
/// as of the last slice within `lag` quarter notes of the frame's slice.
fn heard_frames(context: &PieceContext, lag: f64) -> Vec<Option<Label>> {
    let (analysis, slices) = (&context.analysis, &context.piece.slices);
    let segments = settled_segments(analysis, slices);
    let label_at = |&slice: &usize| {
        let segment = segments.iter().rev().find(|s| s.slices.0 <= slice)?;
        let last = analysis.layers.key.get(segment.hypothesis).reads;
        let until = lagged_slice(slices, slice, lag).min(segment.slices.1 - 1);
        let bass = chord_hypothesis_at(analysis, last, until as u32).unit.bass_tpc();
        let chord = segment.reading.chord;
        Some(Label::new(segment.label.key, segment.label.tonicized, chord, bass))
    };
    context.frame_slices.iter().map(label_at).collect()
}

/// Follows a chord hypothesis back to the one that ends on slice `until`, or the earliest before it.
fn chord_hypothesis_at(
    analysis: &Analysis,
    last: ChordHypothesisId,
    until: u32,
) -> &crate::engine::model::ChordHypothesis {
    let chord = &analysis.layers.chord;
    let mut id = last;
    while chord.get(id).reads > until && chord.get(id).parent != HypothesisId::NONE {
        id = chord.get(id).parent;
    }
    chord.get(id)
}

fn same_but_inversion(a: &Label, b: &Label) -> bool {
    a.key == b.key && a.tonicized == b.tonicized && a.root == b.root && a.quality == b.quality
}

fn same_chord(a: &Label, b: &Label) -> bool {
    a.root == b.root && a.quality == b.quality && a.inversion == b.inversion
}
