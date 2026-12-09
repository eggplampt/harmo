//! Probe for round 24: what the closing charges of the ranking at the end change, by comparing the
//! reading ranked first at the end with the hypothesis that leads the beam at the last slice, where they differ.

use crate::bench::metrics::is_exact_match;
use crate::bench::oracle;
use crate::bench::runner::{BenchPiece, EvalConfig, hypothesis_frames, top_frames};
use crate::engine::ruleset::RuleSet;
use crate::engine::search::analyze;
use crate::theory::label::Label;
use rayon::prelude::*;
use serde::Serialize;

/// The frames of one piece that the reading ranked first at the end and the last slice's leader each have right.
#[derive(Clone, Debug, Serialize)]
pub struct FinalSwitch {
    pub piece: String,
    pub labelled: u64,
    pub top_right: u64,
    pub leader_right: u64,
    /// Whether the reading ranked first at the end is another hypothesis than the leader at the last slice.
    pub differs: bool,
}

pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<FinalSwitch> {
    pieces.par_iter().map(|piece| probe_piece(piece, rules, config)).collect()
}

fn probe_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> FinalSwitch {
    oracle::install(piece);
    let analysis = analyze(&piece.slices, rules, &config.engine);
    let top = top_frames(&analysis, piece);
    let leader = analysis.layers.key.ranking(piece.slices.len() - 1).and_then(|r| r.first());
    let differs = leader.is_some_and(|l| analysis.settled.first().is_some_and(|t| t.0 != l));
    let led = match leader.filter(|_| differs) {
        Some(l) => hypothesis_frames(&analysis, piece, l, top.len()),
        None => top.clone(),
    };
    let main = &piece.analyses[0].1;
    let right = |frames: &[Option<Label>]| {
        let is_right = |(e, f): (&Option<Label>, &Option<Label>)| {
            e.is_some_and(|e| f.is_some_and(|f| is_exact_match(&f, &e)))
        };
        main.iter().zip(frames).filter(|&pair| is_right(pair)).count() as u64
    };
    FinalSwitch {
        piece: piece.id.clone(),
        labelled: main.iter().flatten().count() as u64,
        top_right: right(&top),
        leader_right: right(&led),
        differs,
    }
}
