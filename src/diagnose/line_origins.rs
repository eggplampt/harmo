//! Probe for round 26: where the wrong key that the reading ranked first at the end holds through a single line or a
//! unison began. For each frame of such a stretch whose key is wrong, it walks back to the start of
//! the run in which the reading ranked first at the end holds that key and the main analyst does not, and gathers the
//! frames by that origin, with what the beam held at the origin and which rules led there.
//! Not part of the benchmark.

use super::error_kind::ErrorKind;
use super::key_relation::relate_keys;
use super::key_split::is_identical_chord;
use super::key_split_tally::key_error_frames;
use super::line_texture::{LineTexture, find_line_stretches};
use super::piece_context::PieceContext;
use super::piece_errors::frame_kinds;
use crate::bench::equivalence_detail::JudgedReading;
use crate::bench::frames::FRAME;
use crate::bench::runner::{BenchPiece, EvalConfig, lagged_beam, now_frames};
use crate::engine::history::segment_at;
use crate::engine::ruleset::RuleSet;
use crate::engine::trace_difference::trace_difference;
use crate::theory::key::Key;
use crate::theory::label::Label;
use rayon::prelude::*;
use serde::Serialize;
use std::collections::BTreeMap;

/// The rules kept in an origin's evidence, largest first.
const EVIDENCE_LIMIT: usize = 8;

#[derive(Serialize)]
pub struct Origin {
    pub piece: String,
    pub set: String,
    pub time: f64,
    pub measure: String,
    /// engine moved (the reading ranked first at the end changes key there), expert moved (the analyst changes key
    /// and the reading ranked first at the end holds its key), or opening (no labeled frame before).
    pub how: &'static str,
    pub relation: &'static str,
    pub expert: String,
    pub engine: String,
    /// The texture of the origin's slice: a line texture, or chords.
    pub texture: &'static str,
    /// Distinct pitch classes sounding in the origin's slice.
    pub pitch_classes: usize,
    /// Frames of lines and unisons, after the origin and outside the stretch it lies in,
    /// whose wrong key comes from it: all of them, those whose key an equivalence credits, those naming the identical
    /// chord, and the rest (the key split's error part).
    pub carried: u64,
    pub carried_key_eq: u64,
    pub carried_same_chord: u64,
    pub carried_error: u64,
    /// Such frames whose origin lies inside the same stretch: the key went wrong in the line.
    pub inside: u64,
    pub inside_error: u64,
    /// Carried error frames at which the reading held at the moment has the analyst's key.
    pub carried_error_now_right: u64,
    /// The start of the first stretch the origin carries into, in quarter notes.
    pub line_start: Option<f64>,
    /// The first time, from the origin on, at which the best hypothesis of the beam reads the
    /// origin's slice in the first-ranked reading's key.
    pub taken_over: Option<f64>,
    /// The length of the wrong-key run from the origin, in quarter notes.
    pub run_quarters: f64,
    pub evidence: Option<OriginEvidence>,
}

/// The beam a short time after the origin's slice, as the listener held it then.
#[derive(Serialize)]
pub struct OriginEvidence {
    /// The key the best hypothesis reads at the origin.
    pub leader_key: String,
    /// The best hypothesis's score less that of the best one reading the analyst's key there.
    pub gap: Option<f32>,
    /// Where the two parted, in quarter notes.
    pub parted: Option<f64>,
    /// Each rule's share of the gap, positive where it favours the leader.
    pub rules: Vec<(&'static str, f32)>,
}

pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<Origin> {
    pieces.par_iter().flat_map(|piece| probe_piece(piece, rules, config)).collect()
}

fn probe_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> Vec<Origin> {
    let context = PieceContext::new(piece, rules, config);
    let kinds = frame_kinds(&context);
    let tally = Tally::new(&context, &kinds, config);
    let mut origins: BTreeMap<usize, Origin> = BTreeMap::new();
    for stretch in find_line_stretches(&piece.slices) {
        if !matches!(stretch.texture, LineTexture::Line | LineTexture::Unison) {
            continue;
        }
        let slice_of = &context.frame_slices;
        let first = slice_of.partition_point(|&s| s < stretch.slices.start);
        let end = slice_of.partition_point(|&s| s < stretch.slices.end);
        for frame in first..end {
            let Some(start) = tally.origin_of(frame) else { continue };
            let origin = origins.entry(start).or_insert_with(|| tally.describe(start, rules, config));
            tally.count(origin, frame, start < first);
            if start < first && origin.line_start.is_none() {
                origin.line_start = Some(first as f64 * FRAME);
            }
        }
    }
    origins.into_values().collect()
}

struct Tally<'a> {
    context: &'a PieceContext<'a>,
    key_errors: Vec<bool>,
    key_rewritten: Vec<bool>,
    now: Vec<Option<Label>>,
}

impl<'a> Tally<'a> {
    fn new(context: &'a PieceContext<'a>, kinds: &[Option<ErrorKind>], config: &EvalConfig) -> Tally<'a> {
        let view = context.piece.expert_view(0, context.judging);
        let reading = JudgedReading::new(&context.top);
        let frames = context.main_frames().len();
        Tally {
            context,
            key_errors: key_error_frames(context, kinds),
            key_rewritten: (0..frames).map(|f| view.is_key_credited_in(&reading, f)).collect(),
            now: now_frames(&context.analysis, context.piece, frames, config),
        }
    }

    fn labels(&self, frame: usize) -> (Option<Label>, Option<Label>) {
        (self.context.main_frames()[frame], self.context.top[frame])
    }

    fn origin_of(&self, frame: usize) -> Option<usize> {
        wrong_key_origin(self.context.main_frames(), &self.context.top, frame)
    }

    fn count(&self, origin: &mut Origin, frame: usize, is_carried: bool) {
        let error = self.key_errors[frame] as u64;
        if !is_carried {
            origin.inside += 1;
            origin.inside_error += error;
            return;
        }
        let (expert, engine) = self.labels(frame);
        origin.carried += 1;
        origin.carried_error += error;
        let is_now_right = self.now[frame].zip(expert).is_some_and(|(n, e)| n.key == e.key);
        origin.carried_error_now_right += error * is_now_right as u64;
        if self.key_rewritten[frame] {
            origin.carried_key_eq += 1;
        } else if is_identical_chord(&expert.unwrap(), &engine.unwrap()) {
            origin.carried_same_chord += 1;
        }
    }

    fn describe(&self, start: usize, rules: &RuleSet, config: &EvalConfig) -> Origin {
        let context = self.context;
        let (expert, engine) = (self.labels(start).0.unwrap(), self.labels(start).1.unwrap());
        let previous = (0..start).rev().find_map(|f| match self.labels(f) {
            (Some(e), Some(t)) => Some((e.key, t.key)),
            _ => None,
        });
        let how = match previous {
            None => "opening",
            Some((_, before)) if before != engine.key => "engine moved",
            Some(_) => "expert moved",
        };
        let slice = context.frame_slices[start];
        let notes = &context.piece.slices[slice].notes;
        let mut classes: Vec<_> = notes.iter().map(|n| n.tpc).collect();
        classes.sort();
        classes.dedup();
        let run_end = (start..context.top.len())
            .find(|&f| self.labels(f).1.is_some_and(|t| t.key != engine.key))
            .unwrap_or(context.top.len());
        Origin {
            piece: context.piece.id.clone(),
            set: context.piece.sets.iter().find(|s| s.starts_with("tune-")).cloned().unwrap_or_default(),
            time: start as f64 * FRAME,
            measure: context.measure_of(start),
            how,
            relation: relate_keys(&expert, &engine).name(),
            expert: expert.key.name(),
            engine: engine.key.name(),
            texture: texture_at(context, slice),
            pitch_classes: classes.len(),
            carried: 0,
            carried_key_eq: 0,
            carried_same_chord: 0,
            carried_error: 0,
            inside: 0,
            inside_error: 0,
            carried_error_now_right: 0,
            line_start: None,
            taken_over: self.taken_over(slice, engine.key),
            run_quarters: (run_end - start) as f64 * FRAME,
            evidence: self.evidence(slice, &expert, rules, config),
        }
    }

    fn evidence(
        &self,
        at: usize,
        expert: &Label,
        rules: &RuleSet,
        config: &EvalConfig,
    ) -> Option<OriginEvidence> {
        let (analysis, slices) = (&self.context.analysis, &self.context.piece.slices);
        let beam = lagged_beam(analysis, slices, at, config.offer_lag)?;
        let leader = beam.first()?;
        let key_of = |h| segment_at(analysis, h, at).map(|s| s.function.key);
        let leader_key = key_of(leader)?;
        let holder = beam.iter().find(|&h| key_of(h) == Some(expert.key));
        let mut evidence =
            OriginEvidence { leader_key: leader_key.name(), gap: None, parted: None, rules: vec![] };
        if let Some(holder) = holder.filter(|&h| h != leader) {
            let (differences, parted) = trace_difference(analysis, slices, rules, (leader, holder));
            evidence.gap = Some(analysis.layers.score(leader) - analysis.layers.score(holder));
            evidence.parted = parted;
            evidence.rules =
                differences.into_iter().take(EVIDENCE_LIMIT).map(|d| (d.rule, d.amount)).collect();
        }
        Some(evidence)
    }
}

impl Tally<'_> {
    fn taken_over(&self, at: usize, key: Key) -> Option<f64> {
        let (analysis, slices) = (&self.context.analysis, &self.context.piece.slices);
        (at..slices.len()).find_map(|s| {
            let leader = analysis.layers.key.ranking(s)?.first()?;
            let reads = segment_at(analysis, leader, at).is_some_and(|seg| seg.function.key == key);
            reads.then_some(slices[s].start)
        })
    }
}

fn texture_at(context: &PieceContext, slice: usize) -> &'static str {
    find_line_stretches(&context.piece.slices)
        .into_iter()
        .find(|s| s.slices.contains(&slice))
        .map_or("chords", |s| s.texture.name())
}

/// Returns the first frame of the run, ending at `frame`, over which the reading ranked first at the end holds its key
/// at `frame` and the analyst holds another, or `None` when the key at `frame` is right or unlabeled.
/// Frames that either side leaves unlabeled do not end the run.
pub fn wrong_key_origin(expert: &[Option<Label>], top: &[Option<Label>], frame: usize) -> Option<usize> {
    let (Some(truth), Some(engine)) = (expert[frame], top[frame]) else { return None };
    if truth.key == engine.key {
        return None;
    }
    let key = engine.key;
    let is_inside = |f: usize| top[f].is_none_or(|t| t.key == key) && expert[f].is_none_or(|e| e.key != key);
    let start = (0..frame).rev().find(|&f| !is_inside(f)).map_or(0, |f| f + 1);
    (start..=frame).find(|&f| expert[f].is_some() && top[f].is_some())
}

#[cfg(test)]
#[path = "line_origins_tests.rs"]
mod tests;
