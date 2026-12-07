//! The cadences of the analysis document: those of the top reading, with the chords that make them,
//! their traces and the cadence readings that other hypotheses of the beam imply for the same arrival,
//! and the cadences that later music revised.

use super::analysis::Status;
use super::cadence_alternatives::{CadenceReading, Ranked, rank_alternatives};
use crate::bench::offer_pool::OfferPool;
use crate::bench::runner::{EvalConfig, lagged_slice};
use crate::cadence::Cadence;
use crate::cadence::judgment::{Judgment, Role};
use crate::cadence::reader::{cadences_now, judgments_of, judgments_top};
use crate::cadence::trace::{Finding, trace_cadences};
use crate::engine::model::KeySegment;
use crate::engine::search::Analysis;
use crate::pitch::tpc_name;
use crate::score::model::Score;
use crate::score::slicing::{Slice, measure_at};
use serde::Serialize;

#[derive(Serialize)]
pub struct CadencesOutput {
    /// The cadences of the top reading, in time order.
    pub top: Vec<CadenceOutput>,
    /// Cadences that the readings held at the moment heard but the top reading does not: revised away.
    pub only_held_at_moment: Vec<CadencePlaceOutput>,
    /// Cadences of the top reading that the readings held at the moment did not hear: revised in.
    pub only_in_top: Vec<CadencePlaceOutput>,
}

#[derive(Serialize)]
pub struct CadenceOutput {
    #[serde(flatten)]
    pub place: CadencePlaceOutput,
    /// Interpretive when another cadence reading of the arrival lies within the interpretive margin.
    pub status: Status,
    /// The chords the detector read, earliest first, ending with the arrival.
    pub chords: Vec<CadenceChordOutput>,
    pub trace: Vec<Finding>,
    /// How far the best hypothesis of the beam implying this cadence falls below the beam's best,
    /// or `None` when no hypothesis within the key margin implies it.
    pub score_gap: Option<f32>,
    /// The other cadence readings of the arrival, best first; a `cadence` of `None` is no cadence.
    pub alternatives: Vec<Ranked>,
}

/// A cadence and where it arrives.
#[derive(Serialize, PartialEq, Debug)]
pub struct CadencePlaceOutput {
    #[serde(flatten)]
    pub cadence: CadenceReading,
    pub slice: usize,
    pub time: f64,
    pub measure: String,
}

#[derive(Serialize)]
pub struct CadenceChordOutput {
    pub role: Role,
    pub time: f64,
    pub chord: String,
    pub figure: String,
    pub key: String,
}

/// What describing the cadences of an analysis needs.
pub struct CadenceContext<'a> {
    pub score: &'a Score,
    pub slices: &'a [Slice],
    pub analysis: &'a Analysis,
    pub config: &'a EvalConfig,
}

/// Describes the cadences of the top reading and those that later music revised.
pub fn cadences_output(context: &CadenceContext) -> CadencesOutput {
    let (analysis, slices, lag) = (context.analysis, context.slices, context.config.offer_lag);
    let judgments = judgments_top(analysis, slices, lag);
    let traces = trace_cadences(&judgments, slices);
    let top: Vec<Cadence> = judgments.iter().map(Judgment::cadence).collect();
    let now = cadences_now(analysis, slices, lag);
    let missing_from = |cadences: &[Cadence], from: &[Cadence]| -> Vec<CadencePlaceOutput> {
        cadences.iter().filter(|c| !from.contains(c)).map(|c| place(context, c)).collect()
    };
    CadencesOutput {
        top: judgments.iter().zip(traces).map(|(j, trace)| cadence_output(context, j, trace)).collect(),
        only_held_at_moment: missing_from(&now, &top),
        only_in_top: missing_from(&top, &now),
    }
}

fn cadence_output(context: &CadenceContext, judgment: &Judgment, trace: Vec<Finding>) -> CadenceOutput {
    let cadence = judgment.cadence();
    let ranked = rank_alternatives(
        &readings_in_beam(context, cadence.slice),
        Some(CadenceReading::of(&cadence)),
        context.config.offer_count,
    );
    let is_open = ranked.alternatives.iter().any(|a| a.score_gap <= context.config.interpretive_margin);
    CadenceOutput {
        place: place(context, &cadence),
        status: if is_open { Status::Interpretive } else { Status::Determined },
        chords: judgment
            .chords
            .iter()
            .map(|chord| chord_output(&chord.segment, chord.role, context))
            .collect(),
        trace,
        score_gap: ranked.own_gap,
        alternatives: ranked.alternatives,
    }
}

/// Returns the cadence reading that each hypothesis of the beam `lag` quarter notes after slice `at`
/// implies for that slice, with its score gap below the best of the beam, best first,
/// for the hypotheses within the key margin.
fn readings_in_beam(context: &CadenceContext, at: usize) -> Vec<(Option<CadenceReading>, f32)> {
    let (analysis, slices, config) = (context.analysis, context.slices, context.config);
    let Some(pool) = OfferPool::after(analysis, lagged_slice(slices, at, config.offer_lag)) else {
        return vec![];
    };
    let reading = |hypothesis| {
        let judgments = judgments_of(analysis, slices, hypothesis, config.offer_lag);
        let cadence = judgments.iter().map(Judgment::cadence).find(|cadence| cadence.slice == at);
        (cadence.as_ref().map(CadenceReading::of), pool.best - analysis.layers.score(hypothesis))
    };
    pool.within(analysis, config.key_offer_margin).map(reading).collect()
}

fn chord_output(segment: &KeySegment, role: Role, context: &CadenceContext) -> CadenceChordOutput {
    let label = segment.label();
    CadenceChordOutput {
        role,
        time: context.slices[segment.heard.start as usize].start,
        chord: format!("{}{}", tpc_name(segment.heard.chord.root), segment.heard.chord.quality.label()),
        figure: label.figure(),
        key: label.key.name(),
    }
}

fn place(context: &CadenceContext, cadence: &Cadence) -> CadencePlaceOutput {
    let time = context.slices[cadence.slice].start;
    let measures = &context.score.measures;
    CadencePlaceOutput {
        cadence: CadenceReading::of(cadence),
        slice: cadence.slice,
        time,
        measure: measures[measure_at(measures, time)].number.clone(),
    }
}
