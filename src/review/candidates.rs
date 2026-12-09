//! Finds the spans of a piece whose reading could be put to a judge, with the source of each reading.

use crate::bench::equivalence::ExpertView;
use crate::bench::equivalence_detail::JudgedReading;
use crate::bench::frames::{FRAME, label_runs};
use crate::bench::runner::{BenchPiece, EvalConfig};
use crate::bench::surface_split::chord_set;
use crate::theory::label::Label;
use serde::Serialize;

/// A span is judged only if it lasts at least this many frames, a quarter note,
/// so that the judge weighs a chord and not the timing of a change.
pub const MINIMUM_FRAMES: usize = 8;

/// A misplaced label is taken from this many frames later, four quarter notes.
const MISPLACED_BY: usize = 32;

/// Where a reading on the sheet comes from.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize)]
pub enum Source {
    /// The engine's first-ranked reading where it departs from the main analyst and from the second, if any.
    Engine,
    /// The engine's first-ranked reading where it departs from the main analyst and matches the second.
    EngineShared,
    /// One analyst's reading where the piece's two analysts depart from each other.
    ExpertContested,
    /// The only analyst's reading where the engine departs from it.
    Expert,
    /// The main analyst's label from four quarter notes later, on another root: a wrong reading.
    Misplaced,
}

impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Source::Engine => "engine, departing from every analyst",
            Source::EngineShared => "engine, sharing the second analyst's reading",
            Source::ExpertContested => "expert, where two experts differ",
            Source::Expert => "expert, where the engine differs",
            Source::Misplaced => "misplaced label",
        }
    }
}

/// A span of frames with the reading to judge there, shown within the analysis `shown`.
pub struct Candidate {
    pub source: Source,
    pub start: usize,
    pub end: usize,
    /// The analysis the judge sees, frame by frame: the reading to judge with its own context.
    pub shown: Vec<Option<Label>>,
}

/// Returns every candidate of a piece, given the engine's first-ranked reading of it.
pub fn candidates(piece: &BenchPiece, top: &[Option<Label>], config: &EvalConfig) -> Vec<Candidate> {
    let main = &piece.analyses[0].1;
    let second = piece.analyses.get(1).map(|(_, labels)| labels.as_slice());
    let views: Vec<ExpertView> =
        (0..piece.analyses.len()).map(|i| piece.expert_view(i, config.judging())).collect();
    let mut found = engine_candidates(top, &views);
    match second {
        Some(second) => found.extend(contested_candidates(main, second, &views)),
        None => found.extend(expert_candidates(main, &found)),
    }
    found.extend(misplaced_candidates(main, &[Some(top), second]));
    found
}

/// Returns the runs of frames, at least `MINIMUM_FRAMES` long, over which both analyses keep one label each.
fn joint_runs(a: &[Option<Label>], b: &[Option<Label>]) -> Vec<(usize, usize)> {
    let starts = label_runs(a).into_iter().chain(label_runs(b)).map(|(start, _)| start);
    let mut cuts: Vec<usize> = starts.filter(|&start| start < a.len()).chain([a.len()]).collect();
    cuts.sort_unstable();
    cuts.dedup();
    let is_labelled = |frame: usize| a[frame].is_some() && b.get(frame).is_some_and(|l| l.is_some());
    let spans = cuts.windows(2).map(|pair| (pair[0], pair[1]));
    spans.filter(|&(start, end)| end - start >= MINIMUM_FRAMES && is_labelled(start)).collect()
}

/// How a reading stands against an analyst over a span: matching under the equivalences on every frame,
/// on none, or on some.
#[derive(PartialEq)]
enum Standing {
    Matches,
    Departs,
    Mixed,
}

fn standing(view: &ExpertView, reading: &JudgedReading, (start, end): (usize, usize)) -> Standing {
    let credited = (start..end).filter(|&frame| view.credit_in(reading, frame).is_some()).count();
    match credited {
        0 => Standing::Departs,
        n if n == end - start => Standing::Matches,
        _ => Standing::Mixed,
    }
}

fn engine_candidates(top: &[Option<Label>], views: &[ExpertView]) -> Vec<Candidate> {
    let reading = JudgedReading::new(top);
    let departures = joint_runs(top, views[0].labels)
        .into_iter()
        .filter(|&span| standing(&views[0], &reading, span) == Standing::Departs);
    let source = |span| match views.get(1).map(|second| standing(second, &reading, span)) {
        Some(Standing::Matches) => Some(Source::EngineShared),
        Some(Standing::Mixed) => None,
        Some(Standing::Departs) | None => Some(Source::Engine),
    };
    departures
        .filter_map(|span| {
            Some(Candidate { source: source(span)?, start: span.0, end: span.1, shown: top.to_vec() })
        })
        .collect()
}

/// Returns each analyst's reading of the spans where neither matches the other under the equivalences.
fn contested_candidates(
    main: &[Option<Label>],
    second: &[Option<Label>],
    views: &[ExpertView],
) -> Vec<Candidate> {
    let readings = [JudgedReading::new(main), JudgedReading::new(second)];
    let is_contested = |span: &(usize, usize)| {
        standing(&views[0], &readings[1], *span) == Standing::Departs
            && standing(&views[1], &readings[0], *span) == Standing::Departs
    };
    let spans: Vec<(usize, usize)> = joint_runs(main, second).into_iter().filter(is_contested).collect();
    let of = |shown: &[Option<Label>]| {
        let shown = shown.to_vec();
        spans.iter().map(move |&(start, end)| Candidate {
            source: Source::ExpertContested,
            start,
            end,
            shown: shown.clone(),
        })
    };
    of(main).chain(of(second)).collect()
}

/// Returns the only analyst's reading of the spans where the engine departs from it.
fn expert_candidates(main: &[Option<Label>], engine: &[Candidate]) -> Vec<Candidate> {
    let spans = engine.iter().filter(|c| c.source == Source::Engine);
    spans
        .map(|c| Candidate { source: Source::Expert, start: c.start, end: c.end, shown: main.to_vec() })
        .collect()
}

/// Returns the main analyst's labels with one replaced by the label four quarter notes later,
/// where that label has another root and names a chord that no reading of the span names.
fn misplaced_candidates(main: &[Option<Label>], others: &[Option<&[Option<Label>]>]) -> Vec<Candidate> {
    let mut found = Vec::new();
    for (start, end) in label_runs(main) {
        let (Some(right), Some(Some(wrong))) = (main[start], main.get(start + MISPLACED_BY)) else {
            continue;
        };
        let readings = others.iter().flatten().filter_map(|labels| labels.get(start).copied().flatten());
        let is_new = std::iter::once(right).chain(readings).all(|l| chord_set(&l) != chord_set(wrong));
        if end - start >= MINIMUM_FRAMES && wrong.root != right.root && is_new {
            let mut shown = main.to_vec();
            shown[start..end].fill(Some(*wrong));
            found.push(Candidate { source: Source::Misplaced, start, end, shown });
        }
    }
    found
}

/// Returns the time in quarter notes at which a frame begins.
pub fn frame_time(frame: usize) -> f64 {
    frame as f64 * FRAME
}

#[cfg(test)]
#[path = "candidates_tests.rs"]
mod tests;
