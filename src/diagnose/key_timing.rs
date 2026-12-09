//! Probe for round 23: when the first-ranked reading's key is wrong where the analysts agree,
//! whether it is late or early against the main analyst's change of key,
//! confuses tonicization with modulation, or is wrong throughout an area.
//! Not part of the benchmark.

use super::error_kind::ErrorKind;
use super::key_areas::{KeyArea, area_index, displacements, key_areas};
use super::key_onset::key_rank;
use super::key_timing_boundary::{Placement, place_boundary};
use super::key_timing_class::{RunFacts, classify};
use super::piece_context::PieceContext;
use super::piece_errors::frame_kinds;
use super::spans::group_spans;
use crate::bench::frames::FRAME;
use crate::bench::runner::{BenchPiece, EvalConfig, lagged_slice};
use crate::engine::ruleset::RuleSet;
use crate::score::slicing::measure_at;
use crate::theory::key::Key;
use rayon::prelude::*;
use serde::Serialize;

/// One run of consecutive frames with the same wrong key error.
#[derive(Clone, Debug, Serialize)]
pub struct TimingRun {
    pub piece: String,
    pub sets: Vec<String>,
    pub measure: String,
    pub start: usize,
    pub end: usize,
    pub is_sustained: bool,
    pub class: &'static str,
    pub expert_key: String,
    pub engine_key: String,
    pub previous_key: Option<String>,
    pub next_key: Option<String>,
    pub expert_tonicizes: bool,
    pub engine_tonicizes: bool,
    /// The analyst's area holding the run, in frames, and the share of it the run covers.
    pub area: (usize, usize),
    pub area_share: f64,
    /// Frames on which the analyst's key is offered by layer from the beam two quarters later,
    /// in that beam below the offer, or absent from it.
    pub beam: [u64; 3],
    /// For late and early runs, where the first-ranked reading's change of key lies against the analyst's.
    pub placement: Option<Placement>,
    /// On pieces with a second analysis, for late and early runs: how far the second analyst places
    /// the same change of key from the main analyst, in quarter notes, if the second analyst makes it.
    pub peer_shift: Option<f64>,
}

/// A change of key that both analysts make, and what the reading ranked first at the end does where they differ.
#[derive(Clone, Debug, Serialize)]
pub struct PeerBoundary {
    pub piece: String,
    pub sets: Vec<String>,
    pub measure: String,
    pub from: String,
    pub to: String,
    /// The second analyst's change minus the main analyst's, in quarter notes and in bars.
    pub shift: f64,
    pub shift_bars: f64,
    /// Frames between the two changes on which the reading ranked first at the end has the main analyst's key,
    /// the second analyst's, or another.
    pub engine: [u64; 3],
}

/// Everything the probe finds in one piece, with the frames the main analyst labels.
pub struct PieceTiming {
    pub sets: Vec<String>,
    pub frames: u64,
    /// How many times the main analyst changes key.
    pub main_changes: u64,
    pub runs: Vec<TimingRun>,
    pub peer: Option<Vec<PeerBoundary>>,
}

pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<PieceTiming> {
    pieces.par_iter().map(|piece| probe_piece(&PieceContext::new(piece, rules, config), config)).collect()
}

fn probe_piece(context: &PieceContext, config: &EvalConfig) -> PieceTiming {
    let main = context.main_frames();
    let areas = key_areas(main);
    let kinds = frame_kinds(context);
    let key_error = |frame: usize| match kinds[frame]? {
        ErrorKind::Key { is_sustained, .. } => {
            Some((frame, (main[frame]?.key, context.top[frame]?.key, is_sustained)))
        }
        _ => None,
    };
    let wrong: Vec<_> = (0..kinds.len()).filter_map(key_error).collect();
    let runs = group_spans(&wrong)
        .into_iter()
        .map(|span| describe_run(context, config, &areas, (span.start, span.start + span.frames)))
        .collect();
    PieceTiming {
        sets: context.piece.sets.clone(),
        frames: main.iter().flatten().count() as u64,
        main_changes: areas.len().saturating_sub(1) as u64,
        runs,
        peer: context.piece.analyses.get(1).map(|(_, peer)| peer_boundaries(context, &areas, peer)),
    }
}

fn describe_run(
    context: &PieceContext,
    config: &EvalConfig,
    areas: &[KeyArea],
    (start, end): (usize, usize),
) -> TimingRun {
    let (main, top) = (context.main_frames(), &context.top);
    let (expert, engine) = (main[start].expect("wrong frames are labeled"), top[start].expect("and read"));
    let index = area_index(areas, start).expect("labeled frames lie in an area");
    let tonicizes = |frames: &[Option<crate::theory::label::Label>], key: Key| {
        frames[start..end].iter().flatten().any(|l| l.tonicized.is_some_and(|t| t.tonic == key.tonic))
    };
    let facts = RunFacts {
        start,
        end,
        area: index,
        engine_key: engine.key,
        expert_tonicizes: tonicizes(main, engine.key),
        engine_tonicizes: tonicizes(top, expert.key),
    };
    let class = classify(areas, &facts);
    let area = areas[index];
    let neighbour = |i: Option<usize>| i.and_then(|i| areas.get(i)).map(|a| a.key.name());
    let placement = place_boundary(top, areas, (index, class), (start, end));
    TimingRun {
        piece: context.piece.id.clone(),
        sets: context.piece.sets.clone(),
        measure: context.measure_of(start),
        start,
        end,
        is_sustained: context.key_runs[start] >= context.sustained_frames,
        class,
        expert_key: expert.key.name(),
        engine_key: engine.key.name(),
        previous_key: neighbour(index.checked_sub(1)),
        next_key: neighbour(Some(index + 1)),
        expert_tonicizes: facts.expert_tonicizes,
        engine_tonicizes: facts.engine_tonicizes,
        area: (area.start, area.end),
        area_share: (end - start) as f64 / (area.end - area.start) as f64,
        beam: beam_status(context, config, (start, end), expert.key),
        placement: placement.map(|p| with_bars(context, p)),
        peer_shift: peer_shift(context, areas, index, class),
    }
}

/// Counts the run's frames by whether the analyst's key is offered by layer,
/// held in the later beam below the offer, or absent from it.
fn beam_status(
    context: &PieceContext,
    config: &EvalConfig,
    (start, end): (usize, usize),
    key: Key,
) -> [u64; 3] {
    let slices = &context.piece.slices;
    let mut counts = [0; 3];
    for frame in start..end {
        let slice = context.frame_slices[frame];
        let rank = key_rank(context, slice, lagged_slice(slices, slice, config.offer_lag), key);
        let status = match rank {
            Some((rank, gap)) if rank < config.offer_count && gap <= config.key_offer_margin => 0,
            Some(_) => 1,
            None => 2,
        };
        counts[status] += 1;
    }
    counts
}

/// The length in quarter notes of the bar that holds `frame`.
pub fn bar_length(context: &PieceContext, frame: usize) -> f64 {
    let measures = &context.piece.measures;
    measures.get(measure_at(measures, frame as f64 * FRAME)).map_or(4.0, |m| m.duration.max(FRAME))
}

fn with_bars(context: &PieceContext, placement: Placement) -> Placement {
    let bar = bar_length(context, placement.boundary);
    Placement {
        distance_bars: placement.distance / bar,
        offset_bars: placement.offset.map(|o| o / bar),
        ..placement
    }
}

fn peer_shift(context: &PieceContext, areas: &[KeyArea], index: usize, class: &str) -> Option<f64> {
    let boundary = match class {
        "late" => areas[index].start,
        "early" => areas[index].end,
        _ => return None,
    };
    let (_, peer) = context.piece.analyses.get(1)?;
    let found = displacements(areas, &key_areas(peer));
    let shift = found.iter().find(|d| d.main == boundary)?;
    Some((shift.peer as f64 - shift.main as f64) * FRAME)
}

fn peer_boundaries(
    context: &PieceContext,
    areas: &[KeyArea],
    peer: &[Option<crate::theory::label::Label>],
) -> Vec<PeerBoundary> {
    let top_key = |f: usize| context.top[f].map(|l| l.key);
    let describe = |d: super::key_areas::Displacement| {
        let mut engine = [0; 3];
        for frame in d.window() {
            let (main_key, peer_key) = if d.main <= frame { (d.to, d.from) } else { (d.from, d.to) };
            let side = [Some(main_key), Some(peer_key)].iter().position(|&k| k == top_key(frame));
            engine[side.unwrap_or(2)] += 1;
        }
        let shift = (d.peer as f64 - d.main as f64) * FRAME;
        PeerBoundary {
            piece: context.piece.id.clone(),
            sets: context.piece.sets.clone(),
            measure: context.measure_of(d.main),
            from: d.from.name(),
            to: d.to.name(),
            shift,
            shift_bars: shift / bar_length(context, d.main),
            engine,
        }
    };
    displacements(areas, &key_areas(peer)).into_iter().map(describe).collect()
}
