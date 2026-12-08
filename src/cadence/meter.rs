//! Where a cadence's chords fall in the meter, as `cadence.arrival_meter` weighs it.

use super::restatement::{ends_under_fermata, measure_start};
use crate::engine::model::KeySegment;
use crate::score::slicing::Slice;
use std::sync::OnceLock;

/// The weakest metric level that counts as a strong beat: a downbeat, or the middle of a bar in duple meter.
pub(super) const STRONG_BEAT: u8 = 3;

/// The metric level of an ordinary beat, the dotted quarter in compound meter.
const BEAT: u8 = 2;

/// How far past an arrival the listener hears a fermata end, in quarter notes.
const HEARD_AHEAD: f64 = 2.0;

/// Why the meter allows an authentic or deceptive cadence to arrive where it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ArrivalMeter {
    /// The arrival begins on a strong beat.
    Strong,
    /// The arrival begins on a stronger beat than its dominant.
    Stronger,
    /// The arrival begins on a beat as strong as its dominant's.
    AsStrong,
    /// The dominant was reached before the last strong beat and holds over it, so the arrival belongs to
    /// that beat though it sounds later.
    HeldDominant,
    /// A fermata ends over the arrival, which takes it out of the meter.
    Fermata,
}

/// Returns why the meter allows the arrival after its dominant, or `None` when it does not.
pub(super) fn authentic_meter(
    slices: &[Slice],
    arrival: &KeySegment,
    dominant: &KeySegment,
) -> Option<ArrivalMeter> {
    let (at, before) = (level(slices, arrival), level(slices, dominant));
    let onset = arrival.heard.start as usize;
    if at >= STRONG_BEAT {
        Some(ArrivalMeter::Strong)
    } else if at > before {
        Some(ArrivalMeter::Stronger)
    } else if at == before {
        Some(ArrivalMeter::AsStrong)
    } else if is_form("held") && holds_over_beat(slices, onset, dominant) {
        Some(ArrivalMeter::HeldDominant)
    } else if is_form("fermata") && ends_under_fermata(slices, onset, HEARD_AHEAD) {
        Some(ArrivalMeter::Fermata)
    } else {
        None
    }
}

/// Returns whether `last` begins on a strong beat, or on a stronger beat than `before`.
pub(super) fn is_strong_arrival(slices: &[Slice], last: &KeySegment, before: &KeySegment) -> bool {
    level(slices, last) >= STRONG_BEAT || level(slices, last) > level(slices, before)
}

/// Returns the metric level at which the segment begins.
pub(super) fn level(slices: &[Slice], segment: &KeySegment) -> u8 {
    slice_level(slices, segment.heard.start as usize)
}

/// Returns the metric level of a slice, counting the middle of a bar of compound duple meter, such as 6/8,
/// as a strong beat, as the middle of a bar of 4/4 is.
fn slice_level(slices: &[Slice], at: usize) -> u8 {
    let level = slices[at].metric_level;
    if level == BEAT && is_form("compound") && is_compound_half_bar(slices, at) { STRONG_BEAT } else { level }
}

/// Returns whether the slice begins halfway through a bar whose half is a dotted note value, as in 6/8.
/// The bar's length is taken from the bar before, which the listener has heard.
fn is_compound_half_bar(slices: &[Slice], at: usize) -> bool {
    let measure = slices[at].measure;
    let previous = measure.checked_sub(1).and_then(|earlier| measure_start(slices, earlier));
    let (Some(start), Some(previous)) = (measure_start(slices, measure), previous) else { return false };
    let half = (start - previous) / 2.0;
    let dotted = (half / 1.5).log2();
    half > 0.0 && (dotted - dotted.round()).abs() < 1e-6 && (slices[at].start - start - half).abs() < 1e-6
}

/// Returns whether the dominant's bass was reached before the last strong beat ahead of the arrival at
/// slice `onset`, and the dominant sounds on that beat: the arrival is delayed past the beat it belongs to.
fn holds_over_beat(slices: &[Slice], onset: usize, dominant: &KeySegment) -> bool {
    let first = dominant.heard.start as usize;
    let Some(beat) = (first..onset).rev().find(|&at| slice_level(slices, at) >= STRONG_BEAT) else {
        return false;
    };
    let root = dominant.heard.chord.root;
    beat > 0 && slices[beat - 1].bass().is_some_and(|bass| bass.tpc == root)
}

/// Returns whether a form of the rule being measured is switched on (round 29 measurement only).
fn is_form(name: &str) -> bool {
    static FORMS: OnceLock<String> = OnceLock::new();
    FORMS.get_or_init(|| std::env::var("HARMO_R29_FORMS").unwrap_or_default()).split(',').any(|f| f == name)
}
