//! Offers the first reading over the root the listener remembers as the bass below the notes sounding at the
//! moment. Where the left hand moves up into the chord, or falls silent under a melody, its notes are inner voices
//! filling in the chord and create no inversion (Kostka, Payne and Almén 2023, p. 115), and which note is the real
//! bass depends on metric placement and register (p. 134).

use crate::engine::model::KeyHypothesisId;
use crate::heard::Heard;
use crate::theory::label::Label;

/// The weakest metric level at which the remembered bass must have been struck: a downbeat, or the middle of a bar
/// of four beats, the strong beats of `chord.bass_restruck`.
const STRONG_LEVEL: u8 = 3;

/// Returns the first reading in root position over the bass remembered at the moment (`memory.bass`), where that
/// bass is the reading's root, was struck on a strong beat, and the reading is not offered yet.
pub fn remembered_bass_reading(
    heard: &Heard,
    offered: &[(KeyHypothesisId, Label)],
) -> Option<(KeyHypothesisId, Label)> {
    let &(holder, first) = offered.first()?;
    let remembered = heard.bass_memory(heard.now())?.remembered?;
    if remembered.tpc != first.root || remembered.onset_level < STRONG_LEVEL {
        return None;
    }
    let label = Label::new(first.key, first.tonicized, first.chord(), first.root);
    let is_new = !offered.iter().any(|(_, seen)| *seen == label);
    is_new.then_some((holder, label))
}

#[cfg(test)]
#[path = "offer_remembered_bass_tests.rs"]
mod tests;
