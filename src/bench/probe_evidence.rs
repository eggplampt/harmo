//! Probe for round 11: what follows each sustained wrong-key region of the reading ranked first at the end,
//! and how the score gap between the best hypothesis and the best one reading the analyst's key
//! there moves as that music is heard. Not part of the benchmark.

use super::frames::{FRAME, frame_slices};
use super::runner::{BenchPiece, EvalConfig, top_frames};
use crate::cadence::reader::cadences_of;
use crate::cadence::{Cadence, CadenceKind};
use crate::diagnose::key_relation::relate_keys;
use crate::engine::model::KeyHypothesisId;
use crate::engine::path::{SegmentReading, segments_of};
use crate::engine::ruleset::RuleSet;
use crate::engine::search::{Analysis, analyze};
use crate::engine::trace_difference::trace_difference;
use crate::theory::key::Key;
use crate::theory::label::Label;
use rayon::prelude::*;
use serde::Serialize;
use std::collections::BTreeMap;

/// Wrong-key runs this many bars or longer count as sustained, as in `diagnose`.
pub(crate) const SUSTAINED_BARS: f64 = 2.0;
/// A hypothesis holds the analyst's key over a region when it reads it on this share of its frames.
const HOLDS: f64 = 0.5;

#[derive(Serialize)]
pub struct Region {
    pub piece: String,
    pub set: String,
    pub start: f64,
    pub end: f64,
    pub measure: String,
    pub expert_key: String,
    pub engine_key: String,
    /// stays (the engine keeps the analyst's previous key), leaves (the analyst keeps the key the
    /// engine leaves), other, or opening (no labeled frame before).
    pub class: &'static str,
    pub relation: &'static str,
    /// The analyst's area in the expert key containing the region: start and end in quarter notes.
    pub area: (f64, f64),
    /// The run of the engine's key containing the region.
    pub engine_run: (f64, f64),
    /// The analyst's key after the area, if any, and whether it is the engine's key.
    pub next_is_engine_key: bool,
    pub previous_is_engine_key: bool,
    /// DCML or phrase-end labels from the region's start to the area's end: (time, kind, key is expert's).
    pub labeled: Vec<(f64, &'static str, bool)>,
    /// Cadences detected in the reading ranked first at the end from the region's start to the area's end (time, kind, key).
    pub top_cadences: Vec<(f64, &'static str, String)>,
    /// Cadences in the expert's key detected in the hypothesis ranked first at the end holding it, from the region's start
    /// to the area's end.
    pub right_cadences: Vec<(f64, &'static str)>,
    pub checkpoints: Vec<Checkpoint>,
    pub frames: usize,
    /// The gap at each slice from the region's start, while some hypothesis holds the analyst's key
    /// over the frames heard so far: (time, gap), ending at the first slice where none does.
    pub trajectory: Vec<(f64, f32)>,
    /// When no hypothesis in the beam holds the analyst's key over the region heard so far any more.
    pub lost: Option<f64>,
    /// The evidence at the last slice where one still did, if it was not the leader.
    pub last_evidence: BTreeMap<&'static str, f32>,
    /// How pruning dropped the last holders, at the slice where they were lost.
    pub prune: Option<PruneAt>,
    /// The first time, from the region's start to the area's end, at which the reading ranked first at the end
    /// reads the analyst's key, if it does.
    pub top_enters: Option<f64>,
}

/// The gaps below the best hypothesis at the slice where the analyst's key was lost.
#[derive(Serialize)]
pub struct PruneAt {
    /// The gap of the best dropped continuation of a holder.
    pub gap: f32,
    /// The gap of the worst hypothesis the beam kept.
    pub cut: f32,
}

#[derive(Serialize)]
pub struct Checkpoint {
    pub name: &'static str,
    pub time: f64,
    /// Best score minus the best score of a hypothesis holding the analyst's key over the region,
    /// or `None` when no hypothesis in the beam holds it.
    pub gap: Option<f32>,
    /// The share of the region's frames that the best holder reads in the analyst's key.
    pub coverage: f64,
    /// Each rule's share of the gap, positive where it favours the best hypothesis.
    pub evidence: BTreeMap<&'static str, f32>,
}

pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<Region> {
    pieces.par_iter().flat_map(|p| probe_piece(p, rules, config)).collect()
}

fn probe_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> Vec<Region> {
    let engine = crate::engine::search::Config { record_pruning: true, ..config.engine.clone() };
    let analysis = analyze(&piece.slices, rules, &engine);
    let top = top_frames(&analysis, piece);
    let expert = &piece.analyses[0].1;
    let sustained = (SUSTAINED_BARS * mean_bar(piece) / FRAME).round() as usize;
    let probe = Probe { piece, analysis: &analysis, rules, expert, top: &top, config };
    wrong_runs(expert, &top)
        .into_iter()
        .filter(|&(start, end)| end - start >= sustained)
        .map(|run| probe.region(run))
        .collect()
}

pub(crate) fn mean_bar(piece: &BenchPiece) -> f64 {
    let total: f64 = piece.measures.iter().map(|m| m.duration).sum();
    if piece.measures.is_empty() { 4.0 } else { total / piece.measures.len() as f64 }
}

/// Maximal runs of frames where both keys are labeled, differ, and stay the same pair.
pub(crate) fn wrong_runs(expert: &[Option<Label>], top: &[Option<Label>]) -> Vec<(usize, usize)> {
    let pair = |f: usize| match (expert[f], top.get(f).copied().flatten()) {
        (Some(e), Some(t)) if e.key != t.key => Some((e.key, t.key)),
        _ => None,
    };
    let mut runs = Vec::new();
    let mut f = 0;
    while f < expert.len() {
        let Some(p) = pair(f) else {
            f += 1;
            continue;
        };
        let start = f;
        while f < expert.len() && pair(f) == Some(p) {
            f += 1;
        }
        runs.push((start, f));
    }
    runs
}

struct Probe<'a> {
    piece: &'a BenchPiece,
    analysis: &'a Analysis,
    rules: &'a RuleSet,
    expert: &'a [Option<Label>],
    top: &'a [Option<Label>],
    config: &'a EvalConfig,
}

impl Probe<'_> {
    fn region(&self, (start, end): (usize, usize)) -> Region {
        let (truth, engine) = (self.expert[start].unwrap(), self.top[start].unwrap());
        let key_of = |labels: &[Option<Label>], f: usize| labels.get(f).copied().flatten().map(|l| l.key);
        let previous = (0..start).rev().find_map(|f| self.expert[f].map(|l| (l.key, key_of(self.top, f))));
        let class = match previous {
            None => "opening",
            Some((before, _)) if before == engine.key => "stays",
            Some((before, _)) if before == truth.key => "leaves",
            _ => "other",
        };
        let area = run_of(self.expert, start, |l| l.is_none_or(|l| l.key == truth.key));
        let engine_run = run_of(self.top, start, |l| l.map(|l| l.key) == Some(engine.key));
        let next_key = (area.1..self.expert.len()).find_map(|f| self.expert[f].map(|l| l.key));
        let previous_key = (0..area.0).rev().find_map(|f| self.expert[f].map(|l| l.key));
        let (t0, t_area_end) = (start as f64 * FRAME, area.1 as f64 * FRAME);
        let labeled = self.labeled(t0, t_area_end, truth.key);
        let slices = &self.piece.slices;
        let top_cadences = self
            .final_cadences(self.analysis.settled.first().map(|r| r.0))
            .into_iter()
            .filter(|c| (t0..t_area_end).contains(&slices[c.slice].start))
            .map(|c| (slices[c.slice].start, c.kind.abbreviation(), c.key.name()))
            .collect();
        let frames: Vec<usize> = frame_slices(slices, self.expert.len())[start..end].to_vec();
        let right_final = self.best_holder_final(&frames, truth.key);
        let right_cadences = self
            .final_cadences(right_final)
            .into_iter()
            .filter(|c| c.key == truth.key && (t0..t_area_end).contains(&slices[c.slice].start))
            .map(|c| (slices[c.slice].start, c.kind.abbreviation()))
            .collect::<Vec<_>>();
        let t_end = end as f64 * FRAME;
        let first_evidence = labeled
            .iter()
            .filter(|l| l.2)
            .map(|l| l.0)
            .chain(right_cadences.iter().map(|c| c.0))
            .fold(f64::INFINITY, f64::min);
        let mut times = vec![("start", t0 + 1.0), ("end", t_end), ("end+8", t_end + 8.0)];
        if first_evidence.is_finite() {
            times.push(("cadence-2", first_evidence - 2.0));
            times.push(("cadence+2", first_evidence + 2.0));
        }
        times.push(("area_end", t_area_end));
        times.push(("area_end+8", t_area_end + 8.0));
        let mut checkpoints: Vec<Checkpoint> = times
            .into_iter()
            .filter_map(|(name, time)| self.checkpoint(name, time, &frames, truth.key))
            .collect();
        checkpoints.push(self.final_checkpoint(&frames, truth.key));
        let horizon = t_area_end.max(t_end) + 16.0;
        let (trajectory, lost, last_evidence, prune) = self.trajectory(&frames, truth.key, horizon);
        let top_enters =
            (start..area.1).find(|&f| key_of(self.top, f) == Some(truth.key)).map(|f| f as f64 * FRAME);
        Region {
            piece: self.piece.id.clone(),
            set: self.piece.sets.iter().find(|s| s.starts_with("tune-")).cloned().unwrap_or_default(),
            start: t0,
            end: t_end,
            measure: measure_at(self.piece, t0),
            expert_key: truth.key.name(),
            engine_key: engine.key.name(),
            class,
            relation: relate_keys(&truth, &engine).name(),
            area: (area.0 as f64 * FRAME, t_area_end),
            engine_run: (engine_run.0 as f64 * FRAME, engine_run.1 as f64 * FRAME),
            next_is_engine_key: next_key == Some(engine.key),
            previous_is_engine_key: previous_key == Some(engine.key),
            labeled,
            top_cadences,
            right_cadences,
            checkpoints,
            frames: end - start,
            trajectory,
            lost,
            last_evidence,
            prune,
            top_enters,
        }
    }

    fn labeled(&self, from: f64, to: f64, key: Key) -> Vec<(f64, &'static str, bool)> {
        let Some(labels) = &self.piece.cadence_labels else { return vec![] };
        labels
            .labels
            .iter()
            .filter(|l| (from..to + 1e-6).contains(&l.time))
            .map(|l| (l.time, l.kind.map_or("end", CadenceKind::abbreviation), l.key == Some(key)))
            .collect()
    }

    fn final_cadences(&self, hypothesis: Option<KeyHypothesisId>) -> Vec<Cadence> {
        hypothesis
            .map(|h| cadences_of(self.analysis, &self.piece.slices, h, self.config.offer_lag))
            .unwrap_or_default()
    }

    /// Returns the share of the region's frames that a hypothesis reads in `key`.
    fn coverage(&self, hypothesis: KeyHypothesisId, frames: &[usize], key: Key) -> f64 {
        let segments = segments_of(self.analysis, &self.piece.slices, hypothesis);
        let in_key = |&slice: &usize| key_at(&segments, slice) == Some(key);
        frames.iter().filter(|s| in_key(s)).count() as f64 / frames.len() as f64
    }

    fn best_holder_final(&self, frames: &[usize], key: Key) -> Option<KeyHypothesisId> {
        let ranking = &self.analysis.settled;
        ranking.iter().map(|r| r.0).find(|&h| self.coverage(h, frames, key) >= HOLDS)
    }

    fn checkpoint(&self, name: &'static str, time: f64, frames: &[usize], key: Key) -> Option<Checkpoint> {
        let slices = &self.piece.slices;
        if time >= slices.last()?.start + slices.last()?.duration {
            return None;
        }
        let at = slices.partition_point(|s| s.start <= time + 1e-6).saturating_sub(1);
        if at < *frames.last()? && name != "start" {
            return None;
        }
        let beam = self.analysis.layers.key.ranking(at)?;
        let best = beam.first()?;
        let holder = beam.iter().map(|h| (h, self.coverage(h, frames, key))).find(|(_, c)| *c >= HOLDS);
        let score = |h| self.analysis.layers.score(h);
        Some(self.describe(name, time, best, holder, score))
    }

    fn final_checkpoint(&self, frames: &[usize], key: Key) -> Checkpoint {
        let ranking = &self.analysis.settled;
        let best = ranking[0].0;
        let holder =
            ranking.iter().map(|r| (r.0, self.coverage(r.0, frames, key))).find(|(_, c)| *c >= HOLDS);
        let score = |h| ranking.iter().find(|r| r.0 == h).map_or(f32::NAN, |r| r.1);
        let end = self.piece.slices.last().map_or(0.0, |s| s.start + s.duration);
        self.describe("final", end, best, holder, score)
    }

    fn describe(
        &self,
        name: &'static str,
        time: f64,
        best: KeyHypothesisId,
        holder: Option<(KeyHypothesisId, f64)>,
        score: impl Fn(KeyHypothesisId) -> f32,
    ) -> Checkpoint {
        let Some((right, coverage)) = holder else {
            return Checkpoint { name, time, gap: None, coverage: 0.0, evidence: BTreeMap::new() };
        };
        let (differences, _) = trace_difference(self.analysis, &self.piece.slices, self.rules, (best, right));
        let evidence = differences.into_iter().map(|d| (d.rule, d.amount)).collect();
        Checkpoint { name, time, gap: Some(score(best) - score(right)), coverage, evidence }
    }
}

/// The gap at each slice while the analyst's key is held, when it was lost, and the evidence before that.
type Trajectory = (Vec<(f64, f32)>, Option<f64>, BTreeMap<&'static str, f32>, Option<PruneAt>);

impl Probe<'_> {
    /// Follows the best hypothesis holding `key` over the region's frames heard by each slice.
    fn trajectory(&self, frames: &[usize], key: Key, horizon: f64) -> Trajectory {
        let slices = &self.piece.slices;
        let (first, layers) = (frames[0], &self.analysis.layers);
        let mut trajectory = Vec::new();
        let mut last = None;
        let mut holders: Vec<KeyHypothesisId> = Vec::new();
        for (at, slice) in slices.iter().enumerate().skip(first) {
            if slice.start > horizon {
                return (trajectory, None, self.evidence_of(last), None);
            }
            let heard: Vec<usize> = frames.iter().copied().filter(|&s| s <= at).collect();
            let Some(beam) = layers.key.ranking(at) else { break };
            let Some(best) = beam.first() else { break };
            let now: Vec<KeyHypothesisId> =
                beam.iter().filter(|&h| share_in_key(self.analysis, h, &heard, key) >= HOLDS).collect();
            let Some(&holder) = now.first() else {
                let prune = self.prune_at(at, &holders);
                return (trajectory, Some(slice.start), self.evidence_of(last), prune);
            };
            trajectory.push((slice.start, layers.score(best) - layers.score(holder)));
            last = Some((best, holder));
            holders = now;
        }
        (trajectory, None, self.evidence_of(last), None)
    }

    /// The gap of the best dropped continuation of the given holders at a slice, and of the beam's worst.
    fn prune_at(&self, at: usize, holders: &[KeyHypothesisId]) -> Option<PruneAt> {
        let layers = &self.analysis.layers;
        let beam = layers.key.ranking(at)?;
        let best = layers.score(beam.first()?);
        let worst = layers.score(beam.get(beam.len() - 1));
        let dropped = self.analysis.pruned.get(at)?.iter().filter(|p| holders.contains(&p.parent));
        let score = dropped.map(|p| p.score).fold(f32::NEG_INFINITY, f32::max);
        score.is_finite().then_some(PruneAt { gap: best - score, cut: best - worst })
    }

    fn evidence_of(&self, pair: Option<(KeyHypothesisId, KeyHypothesisId)>) -> BTreeMap<&'static str, f32> {
        let Some((best, holder)) = pair.filter(|(b, h)| b != h) else { return BTreeMap::new() };
        let (differences, _) =
            trace_difference(self.analysis, &self.piece.slices, self.rules, (best, holder));
        differences.into_iter().map(|d| (d.rule, d.amount)).collect()
    }
}

/// Returns the share of the given slices (one per frame) that a hypothesis reads in `key`,
/// walking back only as far as the first of them.
fn share_in_key(analysis: &Analysis, hypothesis: KeyHypothesisId, frames: &[usize], key: Key) -> f64 {
    let Some(&first) = frames.first() else { return 0.0 };
    let layers = &analysis.layers;
    let mut spans: Vec<(usize, Key)> = Vec::new();
    for last in layers.key.path_back(hypothesis) {
        let segment = layers.segment(last);
        spans.push((segment.heard.start as usize, segment.function.key));
        if (segment.heard.start as usize) <= first {
            break;
        }
    }
    spans.reverse();
    let key_of = |slice: usize| {
        let index = spans.partition_point(|s| s.0 <= slice).checked_sub(1)?;
        Some(spans[index].1)
    };
    frames.iter().filter(|&&s| key_of(s) == Some(key)).count() as f64 / frames.len() as f64
}

fn key_at(segments: &[SegmentReading], slice: usize) -> Option<Key> {
    let index = segments.partition_point(|s| s.slices.0 <= slice).checked_sub(1)?;
    Some(segments[index].reading.function.key)
}

/// Returns the run of frames around `frame` that satisfy `holds`.
fn run_of(labels: &[Option<Label>], frame: usize, holds: impl Fn(Option<Label>) -> bool) -> (usize, usize) {
    let at = |f: usize| holds(labels.get(f).copied().flatten());
    let start = (0..frame).rev().find(|&f| !at(f)).map_or(0, |f| f + 1);
    let end = (frame..labels.len()).find(|&f| !at(f)).unwrap_or(labels.len());
    (start, end)
}

fn measure_at(piece: &BenchPiece, time: f64) -> String {
    let index = crate::score::slicing::measure_at(&piece.measures, time);
    piece.measures.get(index).map_or("?".into(), |m| m.number.clone())
}
