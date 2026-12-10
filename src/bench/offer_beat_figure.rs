//! Offers the first reading's harmony as heard at the beat: in the same key, with the chord member sounding
//! lowest at the beat's onset as its bass, and with or without the seventh as the beat sounds it. A segment's bass
//! is decided over the whole segment, so a chord whose bass moves, or that a lower chord tone undercuts later, is
//! offered in one inversion only; the figure at the beat is the inversion heard there (Kostka, Payne and Almén
//! 2023, p. 115). Beside a first reading offered alone the figure is offered as the beat sounds it; beside other
//! readings, only where its bass is struck at the beat as the lowest note.

use super::beat_figure::triad_of;
use super::figure_offers::beat_figure;
use crate::engine::model::KeyHypothesisId;
use crate::heard::Heard;
use crate::theory::chord::{Chord, Quality};
use crate::theory::label::Label;

/// The metric level from which a slice's onset counts as a beat.
const BEAT_LEVEL: u8 = 2;

/// Returns the figure heard at the beat inside the first reading's harmony, where it is the only reading offered
/// and the figure differs from it.
pub fn beat_figure_reading(
    heard: &Heard,
    offered: &[(KeyHypothesisId, Label)],
) -> Option<(KeyHypothesisId, Label)> {
    let [(holder, first)] = offered else { return None };
    figure_of(heard, (*holder, first))
}

/// Returns, beside other readings, the figure heard at the beat inside the first reading's harmony, where the
/// figure's bass is struck at the onset of the moment's beat as its lowest note, the figure is not offered yet,
/// and no reading after the first names the first reading's chord in another key. A bass struck on the beat is
/// the primary bass of the harmony there (Kostka, Payne and Almén 2023, pp. 115, 134); where the list already
/// asks in which key the chord is heard, a figure in one of those keys adds a second question to one answer.
pub fn struck_figure_reading(
    heard: &Heard,
    offered: &[(KeyHypothesisId, Label)],
) -> Option<(KeyHypothesisId, Label)> {
    let (&(holder, first), others) = offered.split_first()?;
    let is_in_other_key =
        |label: &Label| label.root == first.root && label.reference_key() != first.reference_key();
    if others.is_empty() || others.iter().any(|(_, label)| is_in_other_key(label)) {
        return None;
    }
    let figure = figure_of(heard, (holder, &first))?;
    let is_new = !offered.iter().any(|(_, label)| *label == figure.1);
    (is_new && is_struck_at_beat(heard, &figure.1)).then_some(figure)
}

/// Returns the figure heard at the beat inside the harmony of a reading, where it differs from the reading.
fn figure_of(heard: &Heard, (holder, first): (KeyHypothesisId, &Label)) -> Option<(KeyHypothesisId, Label)> {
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

/// Reports whether the lowest note at the onset of the moment's beat is struck there and spelled as the bass of
/// `label`.
fn is_struck_at_beat(heard: &Heard, label: &Label) -> bool {
    let (slices, now) = (heard.slices(), heard.now());
    let onset = (0..=now).rev().find(|&i| slices[i].metric_level >= BEAT_LEVEL).unwrap_or(now);
    slices[onset].bass().is_some_and(|note| note.attacked && note.tpc == label.bass())
}

/// Reports whether a seventh chord is one whose seventh is commonly heard as a chord member over a dominant:
/// the dominant seventh and the two diminished sevenths.
fn is_dominant_seventh(quality: Quality) -> bool {
    matches!(quality, Quality::DominantSeventh | Quality::DiminishedSeventh | Quality::HalfDiminishedSeventh)
}

/// Returns the first reading over the bass the listener remembers below the notes sounding at the moment
/// (`memory.bass`), where that bass is a member of its chord and the reading is not offered yet. The left hand's
/// notes that move up above the bass are inner voices and create no inversion (Kostka, Payne and Almén 2023,
/// p. 115).
pub fn remembered_bass_reading(
    heard: &Heard,
    offered: &[(KeyHypothesisId, Label)],
) -> Option<(KeyHypothesisId, Label)> {
    let &(holder, first) = offered.first()?;
    let remembered = heard.bass_memory(heard.now())?.remembered?;
    let chord = first.chord();
    chord.members().any(|member| member == remembered.tpc).then_some(())?;
    let label = Label::new(first.key, first.tonicized, chord, remembered.tpc);
    let is_new = !offered.iter().any(|(_, seen)| *seen == label);
    is_new.then_some((holder, label))
}
