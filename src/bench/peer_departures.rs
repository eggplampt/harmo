//! Names the kinds of departure of one reading from an analyst's label,
//! as `diagnose` sorts the engine's errors: by key, then root, function, quality and inversion.

use crate::diagnose::chord_relation::{QualityChange, RootInterval};
use crate::diagnose::error_kind::{ErrorKind, classify_difference};
use crate::diagnose::key_relation::KeyRelation;
use crate::theory::label::Label;
use serde::Serialize;

/// The kinds of departure, each named for what the departing reading does.
pub const KINDS: [&str; 17] = [
    "key: a change of key where the analyst tonicizes",
    "key: a tonicization where the analyst changes key",
    "key: relative",
    "key: a fifth above",
    "key: a fifth below",
    "key: parallel",
    "key: other",
    "root: a third away",
    "root: a fifth away",
    "root: a step away",
    "root: other",
    "function: applied or not",
    "quality: seventh added",
    "quality: seventh left out",
    "quality: other",
    "inversion",
    "no reading",
];

const NO_READING: usize = KINDS.len() - 1;

/// How often readings depart from an analyst's label in one way.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct DepartureCounts {
    /// The engine's first-ranked reading departs from an analyst.
    pub engine: u64,
    /// Of those, the departures that match the piece's other analyst.
    pub engine_shared: u64,
    /// One analyst departs from the other.
    pub analysts: u64,
}

impl DepartureCounts {
    pub fn merge(&mut self, other: &DepartureCounts) {
        self.engine += other.engine;
        self.engine_shared += other.engine_shared;
        self.analysts += other.analysts;
    }
}

/// Returns the index in `KINDS` of how `reading` departs from the analyst's label `reference`.
pub fn departure_kind(reference: &Label, reading: Option<&Label>) -> usize {
    let Some(reading) = reading else {
        return NO_READING;
    };
    match classify_difference(reference, reading, false) {
        ErrorKind::Key { relation, .. } => key_kind(relation),
        ErrorKind::Root(interval) => 7 + root_kind(interval),
        ErrorKind::Function => 11,
        ErrorKind::Quality(change) => 12 + quality_kind(change),
        ErrorKind::Inversion => 15,
        _ => NO_READING,
    }
}

fn key_kind(relation: KeyRelation) -> usize {
    match relation {
        KeyRelation::ExpertTonicizes => 0,
        KeyRelation::EngineTonicizes => 1,
        KeyRelation::Relative => 2,
        KeyRelation::Dominant => 3,
        KeyRelation::Subdominant => 4,
        KeyRelation::Parallel => 5,
        KeyRelation::Other => 6,
    }
}

fn root_kind(interval: RootInterval) -> usize {
    match interval {
        RootInterval::Third => 0,
        RootInterval::Fifth => 1,
        RootInterval::Step => 2,
        RootInterval::Other => 3,
    }
}

fn quality_kind(change: QualityChange) -> usize {
    match change {
        QualityChange::ExtraSeventh => 0,
        QualityChange::MissingSeventh => 1,
        QualityChange::Other => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::Key;

    fn label(key: &str, root: &str, quality: Quality) -> Label {
        let chord = Chord::new(tpc_from_name(root).unwrap(), quality);
        Label::new(Key::parse(key, "major").unwrap(), None, chord, chord.root)
    }

    fn kind(reference: Label, reading: Label) -> &'static str {
        KINDS[departure_kind(&reference, Some(&reading))]
    }

    #[test]
    fn a_reading_in_the_dominant_key_is_a_fifth_above() {
        let name = kind(label("C", "G", Quality::Major), label("G", "G", Quality::Major));
        assert_eq!(name, "key: a fifth above");
    }

    #[test]
    fn a_reading_that_adds_a_seventh_is_named_for_it() {
        let name = kind(label("C", "G", Quality::Major), label("C", "G", Quality::DominantSeventh));
        assert_eq!(name, "quality: seventh added");
    }

    #[test]
    fn a_root_a_fifth_away_in_the_same_key_is_a_root_departure() {
        let name = kind(label("C", "G", Quality::Major), label("C", "C", Quality::Major));
        assert_eq!(name, "root: a fifth away");
    }

    #[test]
    fn a_missing_reading_is_its_own_kind() {
        assert_eq!(KINDS[departure_kind(&label("C", "C", Quality::Major), None)], "no reading");
    }
}
