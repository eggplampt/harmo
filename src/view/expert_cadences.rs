//! A piece's labeled cadences or phrase endings, each with what the bench pairs it with in the engine's first-ranked reading.

use super::expert::EngineReading;
use crate::bench::cadence_labels::{CadenceLabel, CadenceSource};
use crate::bench::cadence_match::match_pairs;
use crate::bench::runner::BenchPiece;
use crate::cadence::reader::cadences_top;
use serde::Serialize;

/// The labeled cadences or phrase endings of a piece.
#[derive(Serialize)]
pub struct ExpertCadences {
    /// True when the labels are phrase endings, which name no cadence type.
    /// They are compared with the first-ranked reading's phrase endings, and labeled cadences with its cadences.
    pub are_phrase_endings: bool,
    pub labels: Vec<ExpertCadence>,
}

/// A labeled cadence or phrase ending.
#[derive(Serialize, PartialEq, Debug)]
pub struct ExpertCadence {
    /// When the chord it arrives on begins, in quarter notes from the start of the piece.
    pub time: f64,
    /// The cadence's type as DCML abbreviates it, or `None` for a phrase ending.
    pub kind: Option<&'static str>,
    pub key: Option<String>,
    /// Whether the reading ranked first at the end has a cadence, or for a phrase ending an ending, within the bench's tolerance.
    pub is_found: bool,
    /// The type of the first-ranked reading's cadence there, when the label is a cadence and one is found.
    pub engine_kind: Option<&'static str>,
}

/// Returns the piece's labels paired as the bench pairs them, or `None` when it has no labels.
pub fn expert_cadences(piece: &BenchPiece, engine: &EngineReading) -> Option<ExpertCadences> {
    let labels = piece.cadence_labels.as_ref()?;
    let are_phrase_endings = labels.source == CadenceSource::PhraseEnds;
    let paired = if are_phrase_endings {
        paired(&labels.labels, engine.phrase_ends, &[])
    } else {
        let detections = cadences_top(engine.analysis, &piece.slices, engine.config.offer_lag);
        let times: Vec<f64> = detections.iter().map(|d| piece.slices[d.slice].start).collect();
        let kinds: Vec<&str> = detections.iter().map(|d| d.kind.abbreviation()).collect();
        self::paired(&labels.labels, &times, &kinds)
    };
    Some(ExpertCadences { are_phrase_endings, labels: paired })
}

/// Pairs each label with what the reading ranked first at the end has at one of `times`, of the type in `kinds` if any are given.
fn paired(labels: &[CadenceLabel], times: &[f64], kinds: &[&'static str]) -> Vec<ExpertCadence> {
    let pairs = match_pairs(labels, times);
    let found_for = |label: usize| pairs.iter().find(|(paired, _)| *paired == label).map(|&(_, found)| found);
    let cadence = |(index, label): (usize, &CadenceLabel)| ExpertCadence {
        time: label.time,
        kind: label.kind.map(|kind| kind.abbreviation()),
        key: label.key.map(|key| key.name()),
        is_found: found_for(index).is_some(),
        engine_kind: found_for(index).and_then(|found| kinds.get(found).copied()),
    };
    labels.iter().enumerate().map(cadence).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cadence::CadenceKind;

    fn label(time: f64) -> CadenceLabel {
        CadenceLabel { time, kind: Some(CadenceKind::Pac), key: None }
    }

    #[test]
    fn a_label_carries_the_type_of_the_cadence_detected_within_the_tolerance() {
        assert_eq!(paired(&[label(4.0)], &[4.5], &["IAC"])[0].engine_kind, Some("IAC"));
    }

    #[test]
    fn a_label_with_nothing_near_it_is_not_found() {
        assert!(!paired(&[label(4.0)], &[8.0], &["PAC"])[0].is_found);
    }

    #[test]
    fn a_phrase_ending_is_found_without_a_type() {
        let found = &paired(&[label(4.0)], &[4.0], &[])[0];
        assert_eq!((found.is_found, found.engine_kind), (true, None));
    }
}
