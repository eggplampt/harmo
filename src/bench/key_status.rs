//! Whether the key held at a moment is settled or open between rival keys.
//!
//! The beam a short time after a slice holds hypotheses in several keys. The key layer is **open**
//! at the slice when the best hypothesis holding another key falls within the interpretive margin
//! of the best hypothesis, and **settled** otherwise. The gap between the two is Temperley's
//! "top-two ratio" measure of tonal clarity, taken in the log scores of the search
//! (Temperley 2007, pp. 116–118): a passage is clear in key when its most probable key is much
//! more probable than the next.

use super::runner::{EvalConfig, lagged_beam};
use crate::engine::history::segment_at;
use crate::engine::model::{Category, KeyHypothesisId, KeySegment};
use crate::engine::search::Analysis;
use crate::score::slicing::Slice;
use serde::Serialize;

/// The best hypothesis of the beam a short time after a slice, and the best one holding another key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyStatus {
    pub leader: KeyHypothesisId,
    pub rival: Option<KeyRival>,
}

/// The best hypothesis that holds another key than the leader's for the slice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyRival {
    pub hypothesis: KeyHypothesisId,
    /// The leader's score minus the rival's.
    pub gap: f32,
}

impl KeyStatus {
    /// Reports whether the rival key lies within `margin` of the leader.
    pub fn is_open(&self, margin: f32) -> bool {
        self.rival.is_some_and(|rival| rival.gap <= margin)
    }
}

/// How the readings of one slice in two rival keys relate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyRivalry {
    /// The same chord, applied in one key and diatonic in the key it tonicizes, as V/V in C against V in G:
    /// tonicization against modulation (Kostka, Payne and Almén 2023, pp. 298–299).
    Scope,
    /// The same chord, read without a tonicization in both keys, as I in C against IV in G:
    /// a chord common to both keys (Kostka, Payne and Almén 2023, pp. 302–303).
    CommonChord,
    /// The same chord, related in some other way, such as a chord applied from both keys.
    SameChord,
    /// Different chords.
    DifferentChord,
}

impl KeyRivalry {
    pub fn name(self) -> &'static str {
        match self {
            KeyRivalry::Scope => "tonicization or modulation",
            KeyRivalry::CommonChord => "common chord",
            KeyRivalry::SameChord => "same chord",
            KeyRivalry::DifferentChord => "different chord",
        }
    }
}

/// Returns the key status of slice `at` from the beam a short time later (see `EvalConfig::offer_lag`).
pub fn key_status_at(
    analysis: &Analysis,
    slices: &[Slice],
    at: usize,
    config: &EvalConfig,
) -> Option<KeyStatus> {
    let beam = lagged_beam(analysis, slices, at, config.offer_lag)?;
    let leader = beam.first()?;
    let key = segment_at(analysis, leader, at)?.function.key;
    let best = analysis.layers.score(leader);
    let holds_other_key = |&hypothesis: &KeyHypothesisId| {
        segment_at(analysis, hypothesis, at).is_some_and(|s| s.function.key != key)
    };
    let rival = beam
        .iter()
        .find(holds_other_key)
        .map(|hypothesis| KeyRival { hypothesis, gap: best - analysis.layers.score(hypothesis) });
    Some(KeyStatus { leader, rival })
}

/// Relates two readings of one slice in different keys.
pub fn key_rivalry(a: &KeySegment, b: &KeySegment) -> KeyRivalry {
    if a.heard.chord != b.heard.chord {
        KeyRivalry::DifferentChord
    } else if tonicizes(a, b) || tonicizes(b, a) {
        KeyRivalry::Scope
    } else if !is_applied(a) && !is_applied(b) {
        KeyRivalry::CommonChord
    } else {
        KeyRivalry::SameChord
    }
}

fn is_applied(segment: &KeySegment) -> bool {
    segment.function.category == Category::Applied
}

/// Reports whether `applied` tonicizes the tonic of the key that `local` is read in.
fn tonicizes(applied: &KeySegment, local: &KeySegment) -> bool {
    is_applied(applied) && applied.function.tonicized.is_some_and(|t| t.tonic == local.function.key.tonic)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::model::{Function, Reading};
    use crate::engine::test_layers::key_segment;
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::{Key, Mode};

    fn key(name: &str) -> Key {
        Key::new(tpc_from_name(name).unwrap(), Mode::Major)
    }

    fn segment(root: &str, function: Function) -> KeySegment {
        let chord = Chord::new(tpc_from_name(root).unwrap(), Quality::Major);
        key_segment(Reading { chord, function })
    }

    fn applied(in_key: &str, target: &str) -> Function {
        Function {
            tonicized: Some(key(target)),
            category: Category::Applied,
            ..Function::diatonic(key(in_key))
        }
    }

    #[test]
    fn an_applied_dominant_against_the_dominant_of_its_target_is_a_question_of_scope() {
        let rivalry =
            key_rivalry(&segment("D", applied("C", "G")), &segment("D", Function::diatonic(key("G"))));
        assert_eq!(rivalry, KeyRivalry::Scope);
    }

    #[test]
    fn a_chord_diatonic_in_both_keys_is_a_common_chord() {
        let rivalry = key_rivalry(
            &segment("C", Function::diatonic(key("C"))),
            &segment("C", Function::diatonic(key("G"))),
        );
        assert_eq!(rivalry, KeyRivalry::CommonChord);
    }

    #[test]
    fn a_chord_applied_from_both_keys_is_another_same_chord_rivalry() {
        let rivalry = key_rivalry(&segment("A", applied("C", "D")), &segment("A", applied("G", "D")));
        assert_eq!(rivalry, KeyRivalry::SameChord);
    }

    #[test]
    fn different_chords_are_a_different_chord_rivalry() {
        let rivalry = key_rivalry(
            &segment("C", Function::diatonic(key("C"))),
            &segment("G", Function::diatonic(key("G"))),
        );
        assert_eq!(rivalry, KeyRivalry::DifferentChord);
    }

    #[test]
    fn a_status_is_open_when_its_rival_lies_within_the_margin() {
        let status = KeyStatus {
            leader: KeyHypothesisId::new(0),
            rival: Some(KeyRival { hypothesis: KeyHypothesisId::new(1), gap: 0.5 }),
        };
        assert!(status.is_open(1.0));
    }

    #[test]
    fn a_status_without_a_rival_is_settled() {
        let status = KeyStatus { leader: KeyHypothesisId::new(0), rival: None };
        assert!(!status.is_open(1.0));
    }
}
