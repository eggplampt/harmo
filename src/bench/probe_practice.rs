//! Round 19 probe: lists the places where full eq's bass practice, level of detail, cadential six-four,
//! dominant, tonicization and pivot equivalences credit the reading ranked first at the end against the main analyst, so that they can be checked by eye,
//! and tells whether each brief chord credited by level of detail lasts a whole beat or bar.

use super::equivalence::{Credit, EXPLAINED_EQUIVALENCES};
use super::equivalence_detail::JudgedReading;
use super::frames::{FRAME, LabelRuns};
use super::runner::{BenchPiece, EvalConfig, top_frames};
use crate::diagnose::piece_errors::describe;
use crate::engine::ruleset::RuleSet;
use crate::engine::search::analyze;
use crate::score::model::Measure;
use crate::score::slicing::measure_at;
use crate::theory::label::Label;
use rayon::prelude::*;
use serde::Serialize;

/// One run of frames credited by one of the equivalences probed.
#[derive(Serialize)]
pub struct Instance {
    pub piece: String,
    pub measure: String,
    pub equivalence: &'static str,
    /// For level of detail, `coarser` where the expert labels the brief chord and `finer` where the engine does;
    /// for tonicization, whether the expert tonicizes and the engine modulates or the reverse.
    pub direction: &'static str,
    /// The run of labels the instance lies in: the brief chord for level of detail, the expert's label for bass.
    pub start: f64,
    pub quarters: f64,
    /// Whether that run starts on a beat and lasts at least a beat, and whether it lasts a bar.
    pub whole_beat: bool,
    pub whole_bar: bool,
    pub credited_frames: usize,
    /// The labels just before the run, within it and just after it.
    pub expert: [String; 3],
    pub engine: [String; 3],
    /// The expert's label and the engine's at the first credited frame.
    pub credited: [String; 2],
}

/// Lists the instances in the engine's first-ranked reading, or with `second` in the second analyst's labels,
/// on the pieces that have a second analysis.
pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig, second: bool) -> Vec<Instance> {
    let reading = |piece: &BenchPiece| match second {
        true => piece.analyses.get(1).map(|(_, labels)| labels.clone()),
        false => Some(top_frames(&analyze(&piece.slices, rules, &config.engine), piece)),
    };
    let instances = |piece: &BenchPiece| reading(piece).map(|top| piece_instances(piece, &top, config));
    pieces.par_iter().filter_map(instances).flatten().collect()
}

fn piece_instances(piece: &BenchPiece, top: &[Option<Label>], config: &EvalConfig) -> Vec<Instance> {
    let reading = JudgedReading::new(top);
    let view = piece.expert_view(0, config.judging());
    let (expert_runs, engine_runs) = (LabelRuns::new(view.labels), LabelRuns::new(top));
    let mut instances: Vec<Instance> = Vec::new();
    for frame in 0..top.len() {
        let Some(credit) = view.credit_in(&reading, frame).filter(|c| EXPLAINED_EQUIVALENCES.contains(c))
        else {
            continue;
        };
        let by_label = top[frame].and_then(|l| view.credit(&l, frame));
        let is_coarser = by_label == Some(credit);
        let runs = if credit == Credit::Detail && !is_coarser { &engine_runs } else { &expert_runs };
        let span = runs.span_at(frame);
        match instances.last_mut() {
            Some(last) if last.start == span.0 as f64 * FRAME && last.equivalence == credit.name() => {
                last.credited_frames += 1;
            }
            _ => {
                let mut found = instance(piece, (view.labels, top), span, (credit, is_coarser));
                found.credited = [view.labels[frame], top[frame]].map(|l| describe(l.as_ref()));
                instances.push(found);
            }
        }
    }
    instances
}

fn instance(
    piece: &BenchPiece,
    (expert, engine): (&[Option<Label>], &[Option<Label>]),
    (start, end): (usize, usize),
    (credit, is_coarser): (Credit, bool),
) -> Instance {
    let around = |labels: &[Option<Label>]| {
        let at =
            |frame: Option<usize>| describe(frame.and_then(|f| labels.get(f)).copied().flatten().as_ref());
        [at(start.checked_sub(1)), at(Some(start)), at(Some(end))]
    };
    let (time, quarters) = (start as f64 * FRAME, (end - start) as f64 * FRAME);
    let measure = &piece.measures[measure_at(&piece.measures, time).min(piece.measures.len() - 1)];
    let beat = beat_length(measure);
    let on_beat = ((time - measure.start) / beat).fract().abs() < 1e-6;
    Instance {
        piece: piece.id.clone(),
        measure: measure.number.clone(),
        equivalence: credit.name(),
        direction: match (credit, is_coarser) {
            (Credit::Detail, true) => "coarser",
            (Credit::Detail, false) => "finer",
            (Credit::Tonicization, true) => "expert tonicizes",
            (Credit::Tonicization, false) => "expert modulates",
            _ => "",
        },
        start: time,
        quarters,
        whole_beat: on_beat && quarters >= beat - 1e-6,
        whole_bar: quarters >= measure.duration - 1e-6,
        credited_frames: 1,
        expert: around(expert),
        engine: around(engine),
        credited: Default::default(),
    }
}

/// Returns the beat in quarter notes: the dotted beat in compound meters, else the written beat.
fn beat_length(measure: &Measure) -> f64 {
    let unit = 4.0 / measure.beat_type.max(1) as f64;
    if measure.beats.is_multiple_of(3) && measure.beats > 3 { 3.0 * unit } else { unit }
}
