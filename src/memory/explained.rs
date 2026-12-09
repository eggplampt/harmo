//! The notes an interpretation has explained as chromatic members of a chord in a key: notes outside
//! the key's scale that it heard as part of a chord in that key, such as the B♭ of V⁴₂/IV in C.

use super::kind::MemoryKind;
use super::pitch::{HALF_LIFE, PitchMemory, REACH};
use crate::engine::model::KeySegment;
use crate::engine::rule::Citation;
use crate::pitch::pitch_class;
use crate::rules::sources::{KOSTKA_PAYNE_ALMEN_2023, TEMPERLEY_2001};
use crate::score::slicing::Slice;
use crate::theory::key::{Degree, Key};

pub const EXPLAINED_NOTES: MemoryKind = MemoryKind {
    id: "memory.explained_notes",
    summary: "The notes outside the scale of a key that an interpretation has heard as members of a \
              chord in that key, such as the B♭ of an applied chord V⁴₂/IV in C, each counting by its \
              duration and fading as the pitch memory fades, within the phrase. Only the latest key \
              in which such notes were heard is kept: notes explained in another key replace them.",
    citations: &[
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 256 (a tonicization by a secondary function: a change of tonic has not taken place)",
        },
        Citation {
            source: TEMPERLEY_2001,
            locator: "pp. 187–188 (a segment heard in context; key has inertia)",
        },
    ],
    params: &[],
};

/// The notes explained as chromatic chord members in one key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExplainedNotes {
    pub key: Key,
    /// The fading weight of each pitch class, as of `at`.
    pub weights: [f32; 12],
    /// The time, in quarter notes, at which `weights` are given.
    pub at: f64,
    /// The phrase in which they were heard.
    pub phrase: usize,
    /// For each pitch class explained, the pitch class of the key's own scale tone on the same letter,
    /// which the chromatic note stands in for: B for the B♭ of V⁴₂/IV in C.
    pub scale_tone: [u8; 12],
}

impl ExplainedNotes {
    /// Returns what is remembered after a segment closes, given what was remembered as it opened.
    pub fn after(
        before: Option<ExplainedNotes>,
        segment: &KeySegment,
        slices: &[Slice],
    ) -> Option<ExplainedNotes> {
        let key = segment.function.key;
        let chord = segment.heard.chord;
        let first = segment.heard.start as usize;
        let Some(opening) = slices.get(first) else { return before };
        let end_time = opening.start + segment.heard.duration;
        let heard = slices[first..].iter().take_while(|s| s.start < end_time - 1e-9);
        let mut weights = [0.0f32; 12];
        let mut scale_tone = before.filter(|b| b.key == key).map_or([u8::MAX; 12], |b| b.scale_tone);
        let mut phrase = slices[first].phrase;
        for slice in heard {
            phrase = slice.phrase;
            let fade = fade(end_time - (slice.start + slice.duration / 2.0)) * slice.duration;
            let is_explained = |tpc| chord.member_index(tpc).is_some() && !key.is_scale_tone(tpc);
            for note in slice.notes.iter().filter(|n| is_explained(n.tpc)) {
                let pc = pitch_class(note.tpc) as usize;
                weights[pc] += fade as f32;
                let degree = key.degree_of(note.tpc);
                scale_tone[pc] = pitch_class(key.tpc_of(Degree { alteration: 0, ..degree }));
            }
        }
        let kept = before.filter(|b| b.key == key && b.phrase == phrase);
        if weights.iter().all(|w| *w == 0.0) {
            return before;
        }
        if let Some(kept) = kept {
            let carried = fade(end_time - kept.at) as f32;
            for (weight, old) in weights.iter_mut().zip(kept.weights) {
                *weight += old * carried;
            }
        }
        Some(ExplainedNotes { key, weights, at: end_time, phrase, scale_tone })
    }

    /// Returns the weight of each pitch class explained in `key`, as the pitch memory would weigh it
    /// at `slice`, or `None` if nothing in `key` is remembered there.
    /// With `borne_out`, a pitch class counts only once the key's own scale tone on its letter
    /// has sounded since it last sounded, as the pitch memory `pitch` at the slice records.
    pub fn at_slice(
        &self,
        key: Key,
        slice: &Slice,
        pitch: &PitchMemory,
        borne_out: bool,
    ) -> Option<[f32; 12]> {
        let distance = slice.start - self.at;
        if self.key != key || self.phrase != slice.phrase || distance > REACH.default {
            return None;
        }
        let carried = fade(distance) as f32;
        let has_returned = |pc: usize| {
            let scale_tone = self.scale_tone[pc] as usize;
            scale_tone < 12 && pitch.last_ended[scale_tone] > pitch.last_ended[pc]
        };
        let counts = |pc: usize| !borne_out || has_returned(pc);
        Some(std::array::from_fn(|pc| if counts(pc) { self.weights[pc] * carried } else { 0.0 }))
    }
}

/// The share of a note's weight left after `distance` quarter notes, as the pitch memory fades.
fn fade(distance: f64) -> f64 {
    0.5f64.powf(distance.max(0.0) / HALF_LIFE.default)
}
