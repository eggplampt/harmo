//! The phrase endings of the analysis document: those of the top reading, with their traces and the
//! other placements that score nearly as well, and the endings that later music revised.

use super::analysis::Status;
use super::cadence_alternatives::CadenceReading;
use crate::bench::runner::EvalConfig;
use crate::cadence::reader::{cadences_now, cadences_top};
use crate::engine::search::Analysis;
use crate::phrase::melody::melody_of;
use crate::phrase::reader::{Music, phrases_now, phrases_top};
use crate::phrase::{Evidence, Finding, PhraseEnding};
use crate::score::model::Score;
use crate::score::slicing::{Slice, measure_at};
use serde::Serialize;

#[derive(Serialize)]
pub struct PhrasesOutput {
    /// The phrase endings of the top reading, in time order.
    pub top: Vec<PhraseEndingOutput>,
    /// Endings that the readings held at the moment heard but the top reading does not: revised away.
    pub only_held_at_moment: Vec<PlaceOutput>,
    /// Endings of the top reading that the readings held at the moment did not hear: revised in.
    pub only_in_top: Vec<PlaceOutput>,
}

#[derive(Serialize)]
pub struct PhraseEndingOutput {
    #[serde(flatten)]
    pub place: PlaceOutput,
    /// Interpretive when another placement of the ending scores within the interpretive margin.
    pub status: Status,
    /// The cadence of the top reading that arrives on the ending, if one does, as `cadences` gives it.
    pub cadence: Option<CadenceReading>,
    /// Each `phrase.*` rule that weighed the ending and the phrase it closes, with its share of the score.
    pub trace: Vec<Finding>,
    /// The other placements within the interpretive margin, closest first.
    pub alternatives: Vec<AlternativeOutput>,
}

/// Where a phrase ending falls: the slice on which its last note or chord begins.
#[derive(Serialize, PartialEq, Debug)]
pub struct PlaceOutput {
    pub slice: usize,
    pub time: f64,
    pub measure: String,
}

#[derive(Serialize)]
pub struct AlternativeOutput {
    /// The other ending, or `None` for no ending between the neighboring ones.
    pub place: Option<PlaceOutput>,
    pub score_gap: f32,
}

/// Describes the phrase endings of the top reading and those that later music revised.
pub fn phrases_output(
    score: &Score,
    slices: &[Slice],
    analysis: &Analysis,
    config: &EvalConfig,
) -> PhrasesOutput {
    let place = |slice: usize| place(score, slices, slice);
    let cadences = cadences_top(analysis, slices, config.offer_lag);
    let melody = melody_of(score);
    let music = Music { slices, melody: &melody };
    let top = phrases_top(&music, &cadences, Evidence::ALL, config.interpretive_margin);
    let now = phrases_now(&music, &cadences_now(analysis, slices, config.offer_lag), Evidence::ALL);
    let missing_from = |endings: &[PhraseEnding], from: &[PhraseEnding]| -> Vec<PlaceOutput> {
        let is_in = |slice: usize| from.iter().any(|ending| ending.slice == slice);
        endings.iter().filter(|e| !is_in(e.slice)).map(|e| place(e.slice)).collect()
    };
    let ending = |ending: &PhraseEnding| PhraseEndingOutput {
        place: place(ending.slice),
        status: if ending.alternatives.is_empty() { Status::Determined } else { Status::Interpretive },
        cadence: cadences.iter().find(|c| c.slice == ending.slice).map(CadenceReading::of),
        trace: ending.findings.clone(),
        alternatives: ending
            .alternatives
            .iter()
            .map(|a| AlternativeOutput { place: a.slice.map(place), score_gap: a.score_gap })
            .collect(),
    };
    PhrasesOutput {
        top: top.iter().map(ending).collect(),
        only_held_at_moment: missing_from(&now, &top),
        only_in_top: missing_from(&top, &now),
    }
}

fn place(score: &Score, slices: &[Slice], slice: usize) -> PlaceOutput {
    let time = slices[slice].start;
    let measures = &score.measures;
    PlaceOutput { slice, time, measure: measures[measure_at(measures, time)].number.clone() }
}
