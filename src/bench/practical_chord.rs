//! The practical verdict on a label's chord where full eq does not credit the label.
//!
//! Each defensible relation is decided by the two labels and the notes sounding in the score.

use super::equivalence::FrameSounds;
use super::equivalence_rules::{is_dominant, is_leading_tone_family};
use super::surface_fit::{PcSet, PcWeights, fit};
use super::surface_split::chord_set;
use crate::diagnose::key_split::is_identical_chord;
use crate::pitch::pitch_class;
use crate::theory::label::Label;

/// How a label's chord stands against the expert's, the defensible relations in the order they are tried.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChordVerdict {
    /// The expert's root, quality and inversion.
    Same,
    /// The expert's chord over another bass, which is the lowest note sounding at the frame
    /// or where the reading's label begins. Kostka, Payne and Almén (2023, p. 134) decide a chord's bass
    /// by "metric placement, duration, and register", so two readers may take different notes.
    Bass,
    /// The expert's triad with a seventh that sounds somewhere under the reading's label,
    /// or the expert's seventh chord as a triad where the seventh is silent at the frame.
    /// Kostka, Payne and Almén (2023, pp. 219, 247) accept either label
    /// when the seventh takes only part of the chord's duration.
    Seventh,
    /// The dominant against the leading-tone chord of the same tonic, which share the dominant function
    /// (Kostka, Payne and Almén 2023, p. 102).
    Dominant,
    /// Another chord that fits the notes sounding under the two labels at least as well as the expert's.
    /// The fit is that of the surface split, a template match in the manner of Pardo and Birmingham (2002):
    /// the notes inside the chord, less those outside it and the chord's tones that do not sound.
    /// Where the place asks for it, the chord must fit the notes sounding at the frame itself as well.
    /// The chord's root and third must both sound at the frame: a chord is identified by the notes that
    /// sound, and without its root a chord "might be heard" as another (Kostka, Payne and Almén 2023, p. 121).
    /// docs/check-changes.md records the change.
    Fit,
    Unexplained,
}

/// A frame with what sounds in the piece.
pub struct ChordPlace<'a> {
    pub sounds: &'a FrameSounds,
    pub frame: usize,
    /// Whether another chord must fit the notes sounding at the frame itself, and not only those of the span.
    pub fit_at_frame: bool,
}

/// A run of frames as (first frame, one past the last frame).
type Span = (usize, usize);

/// Returns how the reading's chord stands against the expert's at the place,
/// given the runs of equal labels of the reading and of the expert that the frame lies in.
pub fn chord_verdict(
    expert: &Label,
    label: &Label,
    place: &ChordPlace,
    [reading_run, expert_run]: [Span; 2],
) -> ChordVerdict {
    if is_identical_chord(expert, label) {
        return ChordVerdict::Same;
    }
    let is_bass_heard = place.is_lowest_at(label, place.frame) || place.is_lowest_at(label, reading_run.0);
    let is_same_root = pitch_class(expert.root) == pitch_class(label.root);
    let shared = (reading_run.0.max(expert_run.0), reading_run.1.min(expert_run.1));
    if !is_bass_heard && pitch_class(expert.bass()) != pitch_class(label.bass()) {
        ChordVerdict::Unexplained
    } else if is_same_root && expert.quality == label.quality {
        ChordVerdict::Bass
    } else if is_same_root && is_triad_and_seventh(expert, label) {
        verdict_if(place.allows_seventh(label, expert, reading_run), ChordVerdict::Seventh)
    } else if is_dominant_pair(expert, label) {
        ChordVerdict::Dominant
    } else {
        let at_frame = (place.frame, place.frame + 1);
        let fits_now = !place.fit_at_frame || place.fits_as_well(label, expert, at_frame);
        let is_heard = place.sounds_root_and_third(label);
        verdict_if(is_heard && fits_now && place.fits_as_well(label, expert, shared), ChordVerdict::Fit)
    }
}

fn verdict_if(holds: bool, verdict: ChordVerdict) -> ChordVerdict {
    if holds { verdict } else { ChordVerdict::Unexplained }
}

fn is_triad_and_seventh(a: &Label, b: &Label) -> bool {
    a.quality.triad() == Some(b.quality) || b.quality.triad() == Some(a.quality)
}

/// Reports whether one label is V or V7 and the other viio, viio7 or viiø7 of the same tonic,
/// whichever key each is written in.
fn is_dominant_pair(a: &Label, b: &Label) -> bool {
    let is_pair =
        |dominant: &Label, leading: &Label| is_dominant(dominant) && is_leading_tone_family(leading);
    a.reference_key().tonic == b.reference_key().tonic && (is_pair(a, b) || is_pair(b, a))
}

impl ChordPlace<'_> {
    /// Reports whether the label's bass is the lowest note sounding at the frame.
    fn is_lowest_at(&self, label: &Label, frame: usize) -> bool {
        self.sounds.lowest[frame] == Some(pitch_class(label.bass()))
    }

    /// Reports whether the label's root and third both sound at the frame.
    fn sounds_root_and_third(&self, label: &Label) -> bool {
        let mut members = label.chord().members().take(2).map(pitch_class);
        let sounding = self.sounds.sounding[self.frame];
        let sounds = |pc: Option<u8>| pc.is_some_and(|pc| sounding & (1 << pc) != 0);
        sounds(members.next()) && sounds(members.next())
    }

    /// Reports whether the notes allow the reading's choice between a triad and its seventh chord:
    /// a seventh that the reading adds sounds somewhere in the reading's run,
    /// and one that it leaves out is silent at the frame.
    fn allows_seventh(&self, label: &Label, expert: &Label, reading_run: Span) -> bool {
        let seventh_of = |l: &Label| l.chord().members().nth(3).map(|tpc| 1u16 << pitch_class(tpc));
        let sounds_at = |frame: usize, bit: u16| self.sounds.sounding[frame] & bit != 0;
        match (seventh_of(label), seventh_of(expert)) {
            (Some(added), None) => (reading_run.0..reading_run.1).any(|frame| sounds_at(frame, added)),
            (None, Some(left_out)) => !sounds_at(self.frame, left_out),
            _ => false,
        }
    }

    /// Reports whether the reading's chord fits the notes sounding in the span
    /// at least as well as the expert's.
    fn fits_as_well(&self, label: &Label, expert: &Label, (start, end): Span) -> bool {
        let weights = frame_weights(&self.sounds.sounding[start..end]);
        let fit_of = |l: &Label| fit(chord_set(l), &weights);
        weights.iter().sum::<f64>() > 0.0 && fit_of(label) >= fit_of(expert) - 1e-9
    }
}

/// Returns how many frames each pitch class sounds in.
fn frame_weights(sounding: &[PcSet]) -> PcWeights {
    let mut weights = [0.0; 12];
    for mask in sounding {
        for (pc, weight) in weights.iter_mut().enumerate() {
            *weight += (mask >> pc & 1) as f64;
        }
    }
    weights
}

#[cfg(test)]
#[path = "practical_chord_tests.rs"]
mod tests;
