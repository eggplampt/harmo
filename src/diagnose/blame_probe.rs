//! Probe for round 27: for each stretch that later listening spoils or corrects, the path that held
//! the moment's reading and the path of the reading ranked first at the end, where they part, where the moment's path is
//! lost, and which rules' charges, on which segments and from which music, make up the gap there.
//! Not part of the benchmark.

use super::blame_hybrid::{HybridGap, Hybrids};
use super::blame_merge::{Merge, MergeGap};
use super::blame_paths::{Keeper, Loss, Paths, ancestor_at, follow};
use super::blame_split::{Blame, NEAR, Split};
use super::blame_stretches::{SPOILED, Stretch, find_stretches};
use super::flow_shape::{NeighbourKeys, shape_of};
use super::frame_runs::key_run_lengths;
use super::piece_context::PieceContext;
use super::piece_errors::{classify_reading, describe};
use crate::bench::equivalence_detail::JudgedReading;
use crate::bench::runner::{BenchPiece, EvalConfig, lagged_slice, now_frames};
use crate::engine::layers::Layers;
use crate::engine::path::settled_segments;
use crate::engine::ruleset::RuleSet;
use crate::theory::label::Label;
use rayon::prelude::*;
use serde::Serialize;
use std::cell::RefCell;

/// One stretch, its two paths and the gap between them.
#[derive(Clone, Debug, Serialize)]
pub struct BlamedStretch {
    pub piece: String,
    pub measure: String,
    /// The stretch's start and end in quarter notes.
    pub time: f64,
    pub end: f64,
    pub frames: u64,
    /// `spoiled` or `corrected`.
    pub flow: &'static str,
    /// The `diagnose` kind and shape of the wrong reading: the first-ranked reading for spoiled, the moment's for corrected.
    pub kind: String,
    pub shape: &'static str,
    pub now: String,
    pub top: String,
    /// Whether an equivalence credits the wrong reading at the first frame.
    pub wrong_credited: bool,
    /// `pruned`, `renamed`, `ranking at the end`, `closing`, or `no keeper` when no hypothesis held the moment's
    /// reading of the whole stretch at its moment.
    pub loss: &'static str,
    /// From the stretch's end to the start of the slice where the moment's path was lost, in quarter notes.
    pub lost_after: Option<f64>,
    /// From the stretch's start to the start of the first slice the two paths read apart; absent
    /// when they share no ancestor.
    pub parted_after: Option<f64>,
    /// The two paths' places in the beam where the moment's path was last held (0 = first).
    pub moment_rank: Option<usize>,
    pub top_rank: Option<usize>,
    /// The first-ranked path's score minus the moment's path's score there.
    pub gap: f32,
    /// What the split does not account for (the gap minus the sum of the blames).
    pub untraced: f32,
    pub blames: Vec<Blame>,
    /// The same against the best hypothesis that reads the stretch as the moment's path does and
    /// the music after the near window as the reading ranked first at the end does; absent where none was held.
    pub hybrid: Option<HybridGap>,
    /// Where the first-ranked path opened the segment the hybrid would have needed, the gap between the
    /// first-ranked path and the hybrid that would have opened it; absent where that segment began by the
    /// stretch's end, or the hybrid was held to the end.
    pub merge: Option<MergeGap>,
}

pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<BlamedStretch> {
    pieces.par_iter().flat_map(|piece| probe_piece(piece, rules, config)).collect()
}

fn probe_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> Vec<BlamedStretch> {
    let context = PieceContext::new(piece, rules, config);
    let main = context.main_frames();
    let now = now_frames(&context.analysis, piece, main.len(), config);
    let describer = Describer {
        context: &context,
        rules,
        neighbours: NeighbourKeys::new(main),
        now_runs: key_run_lengths(main, &now),
        readings: (JudgedReading::new(&context.top), JudgedReading::new(&now)),
        now: &now,
        lag: config.offer_lag,
        top_slices: top_by_slice(&context),
        scratch: RefCell::new(context.analysis.layers.clone()),
    };
    find_stretches(&context, &now).iter().map(|stretch| describer.describe(stretch)).collect()
}

struct Describer<'a> {
    context: &'a PieceContext<'a>,
    rules: &'a RuleSet,
    neighbours: NeighbourKeys,
    now_runs: Vec<usize>,
    /// The reading ranked first at the end and the reading held at the moment, for the equivalences.
    readings: (JudgedReading<'a>, JudgedReading<'a>),
    now: &'a [Option<Label>],
    lag: f64,
    /// The reading ranked first at the end of each slice.
    top_slices: Vec<Option<Label>>,
    /// A copy of the analysis's layers, to add hypothetical hypotheses to.
    scratch: RefCell<Layers>,
}

fn top_by_slice(context: &PieceContext) -> Vec<Option<Label>> {
    let slices = &context.piece.slices;
    let mut readings = vec![None; slices.len()];
    for segment in settled_segments(&context.analysis, slices) {
        readings[segment.slices.0..segment.slices.1].fill(Some(segment.label));
    }
    readings
}

impl Describer<'_> {
    fn describe(&self, stretch: &Stretch) -> BlamedStretch {
        let (context, frame) = (self.context, stretch.frame);
        let slices = &context.piece.slices;
        let expert = context.main_frames()[frame].expect("a stretch is labelled");
        let spoiled = stretch.flow == SPOILED;
        let (wrong, runs, reading) = match spoiled {
            true => (&context.top[..], &context.key_runs, &self.readings.0),
            false => (self.now, &self.now_runs, &self.readings.1),
        };
        let view = context.piece.expert_view(0, context.judging);
        let last = &slices[stretch.slices.1];
        let mut described = BlamedStretch {
            piece: context.piece.id.clone(),
            measure: context.measure_of(frame),
            time: slices[stretch.slices.0].start,
            end: last.start + last.duration,
            frames: stretch.frames,
            flow: stretch.flow,
            kind: classify_reading(context, (wrong, runs), frame, (&expert, wrong[frame].as_ref())).name(),
            shape: shape_of(&expert, wrong[frame].as_ref(), &self.neighbours, frame),
            now: describe(stretch.moment.as_ref()),
            top: describe(stretch.top.as_ref()),
            wrong_credited: view.credit_in(reading, frame).is_some(),
            loss: "no keeper",
            lost_after: None,
            parted_after: None,
            moment_rank: None,
            top_rank: None,
            gap: 0.0,
            untraced: 0.0,
            blames: Vec::new(),
            hybrid: None,
            merge: None,
        };
        if let Some(paths) = self.paths(stretch) {
            self.add_paths(&mut described, stretch, &paths);
        }
        described
    }

    fn paths(&self, stretch: &Stretch) -> Option<Paths> {
        let analysis = &self.context.analysis;
        let slices = &self.context.piece.slices;
        let mut keeper = Keeper::new(analysis, stretch.slices, stretch.moment?);
        follow(&mut keeper, lagged_slice(slices, stretch.slices.1, self.lag), slices.len())
    }

    fn add_paths(&self, described: &mut BlamedStretch, stretch: &Stretch, paths: &Paths) {
        let (analysis, slices) = (&self.context.analysis, &self.context.piece.slices);
        let closed = !matches!(paths.loss, Loss::Pruned | Loss::Renamed);
        let final_score = |h| analysis.settled.iter().find(|r| r.0 == h).map(|r| r.1);
        let score = |h| if closed { final_score(h) } else { None }.unwrap_or(analysis.layers.score(h));
        let split = Split { layers: &analysis.layers, slices, rules: self.rules, stretch: stretch.slices };
        let blames = split.split((paths.top, paths.moment), closed);
        described.loss = match paths.loss {
            Loss::Pruned => "pruned",
            Loss::Renamed => "renamed",
            Loss::FinalRanking => "final ranking",
            Loss::Closing => "closing",
        };
        let lost_at = slices
            .get(paths.last + 1)
            .map_or_else(|| slices[paths.last].start + slices[paths.last].duration, |s| s.start);
        described.lost_after = Some(lost_at - described.end);
        described.parted_after =
            paths.common.map(|c| slices[(c + 1).min(slices.len() - 1)].start - described.time);
        (described.moment_rank, described.top_rank) = paths.ranks;
        described.gap = score(paths.top) - score(paths.moment);
        described.untraced = described.gap - blames.iter().map(|b| b.amount).sum::<f32>();
        described.blames = blames;
        let (hybrid, merge) = self.hybrid(stretch, paths, described.end).unzip();
        (described.hybrid, described.merge) = (hybrid, merge.flatten());
    }

    /// Compares the first-ranked path with the hybrid where the hybrid was last held.
    fn hybrid(&self, stretch: &Stretch, paths: &Paths, end: f64) -> Option<(HybridGap, Option<MergeGap>)> {
        let (analysis, slices) = (&self.context.analysis, &self.context.piece.slices);
        let keeper = Keeper::new(analysis, stretch.slices, stretch.moment?);
        let far = slices.partition_point(|s| s.start < end + NEAR - 1e-6).max(stretch.slices.1 + 1);
        let mut hybrids = Hybrids::new(keeper, &self.top_slices, far);
        let from = lagged_slice(slices, stretch.slices.1, self.lag);
        let (last, hybrid) = hybrids.last_held(from, paths.last)?;
        let held_to_loss = last == paths.last;
        let closed = held_to_loss && !matches!(paths.loss, Loss::Pruned | Loss::Renamed);
        let top = if held_to_loss { paths.top } else { ancestor_at(analysis, analysis.settled[0].0, last) };
        let split = Split { layers: &analysis.layers, slices, rules: self.rules, stretch: stretch.slices };
        let blames = split.split((top, hybrid), closed);
        let lost_at = slices.get(last + 1).map_or(end, |s| s.start);
        let gap = blames.iter().map(|b| b.amount).sum();
        let pruned = (last + 1 < slices.len()).then(|| hybrids.pruned_at(last + 1)).flatten();
        let next_top =
            (last + 1 < slices.len()).then(|| ancestor_at(analysis, analysis.settled[0].0, last + 1));
        let next_gap = pruned.zip(next_top).map(|((_, score, _), top)| analysis.layers.score(top) - score);
        let next = pruned.map_or("not proposed", |p| p.2);
        let next_rank = pruned.map(|p| p.0);
        let hybrid =
            HybridGap { held_to_loss, lost_after: lost_at - end, gap, blames, next, next_rank, next_gap };
        let scratch = &mut self.scratch.borrow_mut();
        let mut merge = Merge { analysis, scratch, slices, split: (self.rules, stretch.slices) };
        let merged = (last + 1 < slices.len()).then(|| merge.compare(&mut hybrids, last + 1)).flatten();
        Some((hybrid, merged))
    }
}
