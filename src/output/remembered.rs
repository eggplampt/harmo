//! What an offered reading's hypothesis remembered of its key as the reading's chord arrived.

use crate::engine::path::SegmentReading;
use crate::engine::ruleset::RuleSet;
use crate::heard::Heard;
use crate::memory::key_memory::{Confirmation, KeyHeld};
use crate::score::slicing::Slice;
use serde::Serialize;

/// The rule whose parameter sets how strong a beat a confirming authentic cadence needs.
const CONFIRMING_RULE: (&str, &str) = ("key.unconfirmed_departure", "strong_beat");

/// The key held in memory as a segment's chord arrived (the memory kind `memory.key_held`).
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct RememberedOutput {
    pub key: String,
    /// When the key's area began, in quarter notes.
    pub since: f64,
    /// The key of the piece's first area.
    pub home: String,
    /// The key of the area before, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub before: Option<String>,
    /// What had confirmed the key by the time the chord arrived, if anything.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub confirmed_by: Option<ConfirmationOutput>,
}

/// What confirmed a key: a phrase ending since its area began, an authentic cadence or a cadential six-four.
/// A phrase ends where a fermata ends.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct ConfirmationOutput {
    /// `phrase_ending`, `authentic_cadence` or `cadential_six_four`.
    pub kind: &'static str,
    /// When it was heard, in quarter notes: where the last slice of the phrase that ended begins,
    /// where the tonic of an authentic cadence arrived, or where the dominant that resolved a cadential
    /// six-four arrived.
    pub at: f64,
}

/// Describes what the hypothesis of a segment heard remembered of its key as the segment's chord arrived,
/// as the rules read it; none for the piece's first segment.
pub fn remembered_output(
    heard: &Heard,
    rules: &RuleSet,
    segment: &SegmentReading,
) -> Option<RememberedOutput> {
    let held = heard.remembered(segment)?.held;
    let slices = heard.slices();
    let strong_beat = rules.param_of(CONFIRMING_RULE.0, CONFIRMING_RULE.1)? as u8;
    let confirmation = held.confirmation(slices, &slices[segment.slices.0], strong_beat);
    Some(RememberedOutput {
        key: held.key.name(),
        since: slices[held.start as usize].start,
        home: held.home.name(),
        before: held.before.map(|key| key.name()),
        confirmed_by: confirmation.map(|confirmation| confirmation_output(confirmation, &held, slices)),
    })
}

fn confirmation_output(confirmation: Confirmation, held: &KeyHeld, slices: &[Slice]) -> ConfirmationOutput {
    let time = |at: u32| slices[at as usize].start;
    match confirmation {
        Confirmation::PhraseEnding => {
            ConfirmationOutput { kind: "phrase_ending", at: phrase_end(held, slices) }
        }
        Confirmation::AuthenticCadence(at) => ConfirmationOutput { kind: "authentic_cadence", at: time(at) },
        Confirmation::CadentialSixFour(at) => ConfirmationOutput { kind: "cadential_six_four", at: time(at) },
    }
}

/// Returns where the last slice of the first phrase to end within a key area begins.
/// A phrase ended within the area.
fn phrase_end(held: &KeyHeld, slices: &[Slice]) -> f64 {
    let start = held.start as usize;
    let phrase = slices[start].phrase;
    let next =
        start + slices[start..].iter().position(|slice| slice.phrase != phrase).expect("a phrase ended");
    slices[next - 1].start
}
