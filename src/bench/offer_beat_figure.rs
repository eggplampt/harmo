//! Offers, beside a first reading offered alone, the same harmony as heard at the beat: in the same key, with
//! the chord member sounding lowest at the beat's onset as its bass, and with or without the seventh as the beat
//! sounds it. A segment's bass is decided over the whole segment, so a chord whose bass moves, or that a lower
//! chord tone undercuts later, is offered in one inversion only; the figure at the beat is the inversion heard
//! there (Kostka, Payne and Almén 2023, p. 115).

use super::beat_figure::triad_of;
use super::figure_offers::beat_figure;
use crate::engine::model::KeyHypothesisId;
use crate::heard::Heard;
use crate::theory::chord::{Chord, Quality};
use crate::theory::label::Label;

/// Returns the figure heard at the beat inside the first reading's harmony, where it is the only reading offered
/// and the figure differs from it.
pub fn beat_figure_reading(
    heard: &Heard,
    offered: &[(KeyHypothesisId, Label)],
) -> Option<(KeyHypothesisId, Label)> {
    let [(holder, first)] = offered else { return None };
    figure_of_first(heard, (*holder, first))
}

/// Returns the figure heard at the beat inside the harmony of the first reading offered, where it differs from it.
pub fn figure_of_first(
    heard: &Heard,
    (holder, first): (KeyHypothesisId, &Label),
) -> Option<(KeyHypothesisId, Label)> {
    let figure = beat_figure(heard, holder)?;
    let quality = if is_dominant_seventh(figure.quality) || figure.quality == triad_of(first.quality) {
        figure.quality
    } else {
        first.quality
    };
    let chord = Chord::new(first.root, quality);
    let named = Chord::new(figure.root, figure.quality);
    let bass = named.members().nth(figure.inversion as usize)?;
    if !chord.members().any(|member| member == bass) {
        return None;
    }
    let label = Label::new(first.key, first.tonicized, chord, bass);
    let is_new_six_four = label.inversion == 2 && quality.triad().is_none() && first.inversion != 2;
    (label != *first && !is_new_six_four).then_some((holder, label))
}

/// Reports whether a seventh chord is one whose seventh is commonly heard as a chord member over a dominant:
/// the dominant seventh and the two diminished sevenths.
fn is_dominant_seventh(quality: Quality) -> bool {
    matches!(quality, Quality::DominantSeventh | Quality::DiminishedSeventh | Quality::HalfDiminishedSeventh)
}
