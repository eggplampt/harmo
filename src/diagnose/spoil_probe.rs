//! Probe for round 24: for each slice whose reading held at the moment is right and whose
//! first-ranked reading at the end is wrong, how the search came to replace it, and which rules separate the reading ranked first at the end
//! from the hypothesis ranked first at the end that kept the moment's reading. Not part of the benchmark.

use super::flow_shape::{NeighbourKeys, shape_of};
use super::piece_context::PieceContext;
use super::piece_errors::{describe, frame_kinds};
use super::spoil_flip::{Flip, Search};
use super::spoil_traces::Traces;
use crate::bench::equivalence_detail::JudgedReading;
use crate::bench::metrics::is_exact_match;
use crate::bench::runner::{BenchPiece, EvalConfig, lagged_beam, lagged_slice, now_frames, reading_at};
use crate::engine::ruleset::RuleSet;
use rayon::prelude::*;
use serde::Serialize;

/// One slice whose spoiled frames share a cause.
#[derive(Clone, Debug, Serialize)]
pub struct SpoiledSlice {
    pub piece: String,
    pub measure: String,
    /// The slice's start in quarter notes.
    pub time: f64,
    pub frames: u64,
    pub kind: String,
    pub shape: &'static str,
    pub now: String,
    pub top: String,
    /// `grew` when the reading ranked first at the end descends from the moment's best hypothesis, whose segment over
    /// the slice grew and was renamed; `overtook` when it descends from a rival that leads the beam at
    /// the last slice; `ranking at the end` when the closing charges put it first.
    pub cause: &'static str,
    /// Whether the rival the reading ranked first at the end descends from already read the slice as the reading ranked first at the end does.
    pub rival_held_top_reading: bool,
    /// Each rule's weighted score along the reading ranked first at the end minus that along the hypothesis ranked first at the end
    /// holding the moment's reading, largest first; empty when no hypothesis at the end holds it.
    pub evidence: Vec<(&'static str, f32)>,
    /// Where the leading hypothesis first stopped reading the slice as at the moment; absent when
    /// the leader at the last slice still reads it so and only the ranking at the end changes it.
    pub flip: Option<Flip>,
    /// Where the reading ranked first at the end does not lead the beam at the last slice, each rule's share of the
    /// final gap between it and the hypothesis that does, closing charges included.
    pub against_last_leader: Vec<(&'static str, f32)>,
    /// The closing charges of that gap, by rule.
    pub closing_against_last_leader: Vec<(&'static str, f32)>,
    /// Whether an equivalence credits the reading ranked first at the end at the slice's first spoiled frame.
    pub top_credited: bool,
}

pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<SpoiledSlice> {
    pieces.par_iter().flat_map(|piece| probe_piece(piece, rules, config)).collect()
}

fn probe_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> Vec<SpoiledSlice> {
    let context = PieceContext::new(piece, rules, config);
    let main = context.main_frames();
    let now = now_frames(&context.analysis, piece, main.len(), config);
    let kinds = frame_kinds(&context);
    let neighbours = NeighbourKeys::new(main);
    let view = piece.expert_view(0, context.judging);
    let top_reading = JudgedReading::new(&context.top);
    let mut by_slice: Vec<(usize, usize, u64)> = Vec::new();
    for (frame, expert) in main.iter().enumerate() {
        let right = |labels: &[Option<_>]| {
            expert.is_some_and(|e| labels[frame].is_some_and(|l| is_exact_match(&l, &e)))
        };
        if right(&now) && !right(&context.top) {
            match by_slice.last_mut() {
                Some(last) if last.0 == context.frame_slices[frame] => last.2 += 1,
                _ => by_slice.push((context.frame_slices[frame], frame, 1)),
            }
        }
    }
    let analysis = &context.analysis;
    let last_leader = analysis.layers.key.ranking(piece.slices.len() - 1).and_then(|r| r.first());
    let last_leader = last_leader.filter(|&l| analysis.settled.first().is_some_and(|t| t.0 != l));
    let mut traces = Traces::new(&context, rules);
    let describe_slice = |traces: &mut Traces, (at, frame, frames): (usize, usize, u64)| {
        let expert = main[frame].expect("a spoiled frame is labelled");
        let (cause, rival_held_top_reading, holder) = traces.cause(at, config);
        let search = Search { analysis: &context.analysis, slices: &piece.slices, rules };
        let lagged = lagged_slice(&piece.slices, at, config.offer_lag);
        let moment = lagged_beam(&context.analysis, &piece.slices, at, config.offer_lag)
            .and_then(|b| b.first())
            .and_then(|b| reading_at(&context.analysis, b, at));
        SpoiledSlice {
            piece: piece.id.clone(),
            measure: context.measure_of(frame),
            time: piece.slices[at].start,
            frames,
            kind: kinds[frame].map_or("-".into(), |k| k.name()),
            shape: shape_of(&expert, context.top[frame].as_ref(), &neighbours, frame),
            now: describe(now[frame].as_ref()),
            top: describe(context.top[frame].as_ref()),
            cause,
            rival_held_top_reading,
            evidence: holder.map(|h| traces.evidence(h)).unwrap_or_default(),
            flip: search.flip(at, lagged, moment),
            top_credited: view.credit_in(&top_reading, frame).is_some(),
            against_last_leader: last_leader.map(|l| traces.evidence(l)).unwrap_or_default(),
            closing_against_last_leader: last_leader.map(|l| traces.closing(l)).unwrap_or_default(),
        }
    };
    by_slice.into_iter().map(|entry| describe_slice(&mut traces, entry)).collect()
}
