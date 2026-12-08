//! The chords that lead to the arrival of an authentic, deceptive or evaded cadence: the cadential dominant,
//! and the chord over a passing bass that may stand between it, or its six-four, and the arrival.

use super::chords::{cadential_dominant_key, dominant, is_cadential_six_four, is_root_triad, submediant};
use crate::engine::model::KeySegment;
use crate::theory::chord::Quality;
use crate::theory::key::{Degree, Key};

/// The chords that lead to an arrival, as the cadence rules read them.
pub(super) struct Approach<'a> {
    pub key: Key,
    /// The root-position dominant, absent when a passing chord follows the six-four in its place.
    pub dominant: Option<&'a KeySegment>,
    /// The chord over a passing bass between the dominant, or its six-four, and the arrival.
    pub passing: Option<Passing<'a>>,
    /// The segments before the dominant, or before the passing chord when there is no dominant.
    pub earlier: &'a [KeySegment],
}

/// A chord over a passing bass in the dominant stage of a cadential progression.
#[derive(Clone, Copy)]
pub(super) struct Passing<'a> {
    pub segment: &'a KeySegment,
    pub kind: PassingKind,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum PassingKind {
    /// A dominant of the submediant over the raised fifth degree, leading to the submediant
    /// (`cadence.deceptive_passing`).
    AppliedToSubmediant,
    /// A dominant over the fourth degree after the cadential six-four, leading to the tonic in first
    /// inversion (`cadence.evaded_arrival`).
    OverFourth,
}

/// Returns the approach to `arrival` from the segments heard before it: a cadential dominant directly
/// before it, or else a passing chord of a kind that leads to this arrival, after a cadential dominant or
/// six-four of the arrival's key.
pub(super) fn approach<'a>(before: &'a [KeySegment], arrival: &KeySegment) -> Option<Approach<'a>> {
    let (last, earlier) = before.split_last()?;
    if let Some(key) = cadential_dominant_key(last) {
        return Some(Approach { key, dominant: Some(last), passing: None, earlier });
    }
    let key = arrival.function.key;
    let kind = passing_kind(last, arrival, key)?;
    let passing = Some(Passing { segment: last, kind });
    let (stage, sooner) = earlier.split_last()?;
    if kind == PassingKind::AppliedToSubmediant && cadential_dominant_key(stage) == Some(key) {
        return Some(Approach { key, dominant: Some(stage), passing, earlier: sooner });
    }
    is_cadential_six_four(stage, key).then_some(Approach { key, dominant: None, passing, earlier })
}

/// Returns the kind of passing chord that `segment` is on the way to `arrival` in `key`, if any.
fn passing_kind(segment: &KeySegment, arrival: &KeySegment, key: Key) -> Option<PassingKind> {
    if segment.function.key != key || arrival.function.key != key || arrival.function.tonicized.is_some() {
        return None;
    }
    if is_root_triad(arrival, submediant(key)) && is_applied_to_submediant(segment, key) {
        return Some(PassingKind::AppliedToSubmediant);
    }
    let over_fourth = segment.heard.bass_tpc() == key.tpc_of(Degree { number: 4, alteration: 0 });
    (is_first_inversion_tonic(arrival, key) && over_fourth && is_dominant_harmony(segment, key))
        .then_some(PassingKind::OverFourth)
}

/// Returns whether the segment is a dominant of the key's submediant, its dominant or leading-tone chord,
/// over the raised fifth degree of the key, the submediant's leading tone.
fn is_applied_to_submediant(segment: &KeySegment, key: Key) -> bool {
    let target = submediant(key);
    let raised_fifth = dominant(key) + 7;
    let is_applied = segment.function.tonicized.is_some_and(|k| k.tonic == target);
    is_applied && segment.heard.bass_tpc() == raised_fifth && is_dominant_harmony_of(segment, target)
}

/// Returns whether the segment is a dominant harmony of `key` heard in the key itself.
fn is_dominant_harmony(segment: &KeySegment, key: Key) -> bool {
    segment.function.tonicized.is_none() && is_dominant_harmony_of(segment, key.tonic)
}

/// Returns whether the chord is a dominant harmony of the tonic `tonic`: a major triad or dominant
/// seventh chord on its fifth, or a diminished triad or diminished or half-diminished seventh chord on its
/// leading tone.
fn is_dominant_harmony_of(segment: &KeySegment, tonic: crate::pitch::Tpc) -> bool {
    let chord = segment.heard.chord;
    let on_fifth =
        chord.root == tonic + 1 && matches!(chord.quality, Quality::Major | Quality::DominantSeventh);
    let on_leading_tone = chord.root == tonic + 5
        && matches!(
            chord.quality,
            Quality::Diminished | Quality::DiminishedSeventh | Quality::HalfDiminishedSeventh
        );
    on_fifth || on_leading_tone
}

/// Returns whether the segment is the key's tonic triad over its third.
fn is_first_inversion_tonic(segment: &KeySegment, key: Key) -> bool {
    let chord = segment.heard.chord;
    segment.function.key == key
        && segment.function.tonicized.is_none()
        && chord.root == key.tonic
        && matches!(chord.quality, Quality::Major | Quality::Minor)
        && segment.heard.bass_tpc() == key.tpc_of(Degree { number: 3, alteration: 0 })
}
