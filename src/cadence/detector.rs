//! Judges whether a key segment that opens completes a cadence, by the rules in `rules`.

use super::CadenceKind;
use super::judgment::{Judgment, Role};
use crate::engine::model::KeySegment;
use crate::pitch::Tpc;
use crate::score::slicing::Slice;
use crate::theory::chord::Quality;
use crate::theory::key::{Degree, Key};

/// The weakest metric level that counts as a strong beat: a downbeat, or the middle of a bar in duple meter.
pub(super) const STRONG_BEAT: u8 = 3;

/// A moment at which a segment opens, in a reading's segments as heard by the time the reading is read.
pub struct Moment<'a> {
    /// The reading's segments in time order, ending with the latest it holds when it is read.
    pub segments: &'a [KeySegment],
    /// The index in `segments` of the segment that opens at the moment.
    pub index: usize,
    pub slices: &'a [Slice],
}

/// Returns the judgment that the segment opening at the moment completes a cadence, if it does.
pub fn detect(moment: &Moment) -> Option<Judgment> {
    let arrival = &moment.segments[moment.index];
    let before = &moment.segments[..moment.index];
    authentic_or_deceptive(moment, arrival, before).or_else(|| half(moment, arrival, before))
}

/// `cadence.cadential_dominant`, `cadence.prolonged_tonic`, `cadence.approach_in_key`,
/// `cadence.authentic_arrival`, `cadence.suspended_arrival`, `cadence.melodic_closure`,
/// `cadence.deceptive_arrival` and `cadence.arrival_meter`.
fn authentic_or_deceptive(moment: &Moment, arrival: &KeySegment, before: &[KeySegment]) -> Option<Judgment> {
    let (dominant, earlier) = before.split_last()?;
    let key = cadential_dominant_key(dominant)?;
    let prolongs_tonic = earlier.last().is_some_and(|s| s.function.key == key && is_root_triad(s, key.tonic));
    let is_strong = is_authentic_meter(moment.slices, arrival, dominant);
    if prolongs_tonic || !is_strong || arrival.function.key != key || arrival.function.tonicized.is_some() {
        return None;
    }
    let (preceding, six_four) = match earlier {
        [.., preceding, six_four] if is_cadential_six_four(six_four, key) => {
            (Some(preceding), Some(six_four))
        }
        [six_four] if is_cadential_six_four(six_four, key) => (None, Some(six_four)),
        _ => (earlier.last(), None),
    };
    if preceding.is_some_and(|s| s.function.key != key) {
        return None;
    }
    let resolution = suspended_resolution(moment, arrival, key);
    let read = [
        (Role::Preceding, preceding),
        (Role::CadentialSixFour, six_four),
        (Role::Dominant, Some(dominant)),
        (Role::Arrival, Some(arrival)),
        (Role::Resolution, resolution),
    ];
    if is_root_triad(arrival, key.tonic) || resolution.is_some() {
        let closing = resolution.unwrap_or(arrival);
        let kind = if is_perfect(moment.slices, closing, key) { CadenceKind::Pac } else { CadenceKind::Iac };
        return Some(Judgment::new(kind, key, &read));
    }
    is_root_triad(arrival, submediant(key)).then(|| Judgment::new(CadenceKind::Deceptive, key, &read))
}

/// Returns the root-position tonic triad that follows the arrival within what is heard, when the arrival
/// brings the tonic in the bass under other tones that resolve to it there.
fn suspended_resolution<'a>(moment: &Moment<'a>, arrival: &KeySegment, key: Key) -> Option<&'a KeySegment> {
    let resolution = moment.segments.get(moment.index + 1)?;
    let is_suspended = arrival.heard.bass_tpc() == key.tonic && !is_root_triad(arrival, key.tonic);
    (is_suspended && resolution.function.key == key && is_root_triad(resolution, key.tonic))
        .then_some(resolution)
}

/// Returns whether an authentic or deceptive arrival begins on a strong beat, or on a beat at least as
/// strong as its dominant's.
fn is_authentic_meter(slices: &[Slice], arrival: &KeySegment, dominant: &KeySegment) -> bool {
    level(slices, arrival) >= STRONG_BEAT || level(slices, arrival) >= level(slices, dominant)
}

pub(super) fn level(slices: &[Slice], segment: &KeySegment) -> u8 {
    slices[segment.heard.start as usize].metric_level
}

/// `cadence.half_arrival` and `cadence.arrival_meter`.
fn half(moment: &Moment, arrival: &KeySegment, before: &[KeySegment]) -> Option<Judgment> {
    let key = arrival.function.key;
    let is_dominant_triad = arrival.function.tonicized.is_none()
        && arrival.heard.chord.root == dominant(key)
        && arrival.heard.chord.quality == Quality::Major
        && arrival.heard.bass_tpc() == arrival.heard.chord.root;
    let later = &moment.segments[moment.index + 1..];
    if !is_dominant_triad || later.iter().any(|segment| continues_dominant(segment, key)) {
        return None;
    }
    let (onset, preceding, six_four) = match before {
        [.., preceding, six_four] if is_cadential_six_four(six_four, key) => {
            (six_four, preceding, Some(six_four))
        }
        [.., preceding] => (arrival, preceding, None),
        [] => return None,
    };
    let read = [
        (Role::Preceding, Some(preceding)),
        (Role::CadentialSixFour, six_four),
        (Role::Arrival, Some(arrival)),
    ];
    is_strong_arrival(moment.slices, onset, preceding).then(|| Judgment::new(CadenceKind::Half, key, &read))
}

/// Returns whether the highest note sounding as the segment begins is the key's tonic.
pub(super) fn is_perfect(slices: &[Slice], arrival: &KeySegment, key: Key) -> bool {
    soprano(&slices[arrival.heard.start as usize]) == Some(key.tonic)
}

/// Returns whether a segment that follows a dominant of `key` shows the dominant to be penultimate,
/// resolving to the tonic or the submediant, or gives it a seventh.
fn continues_dominant(segment: &KeySegment, key: Key) -> bool {
    let chord = segment.heard.chord;
    let resolves = is_root_triad(segment, key.tonic) || is_root_triad(segment, submediant(key));
    let adds_seventh = chord.root == dominant(key) && chord.quality == Quality::DominantSeventh;
    segment.function.key == key && (resolves || adds_seventh)
}

/// Returns the key of which the segment is a cadential dominant: a root-position major triad or
/// dominant seventh chord on the key's fifth degree, not heard as an applied chord.
fn cadential_dominant_key(segment: &KeySegment) -> Option<Key> {
    let (chord, function) = (segment.heard.chord, segment.function);
    let is_dominant = function.tonicized.is_none()
        && chord.root == dominant(function.key)
        && matches!(chord.quality, Quality::Major | Quality::DominantSeventh)
        && segment.heard.bass_tpc() == chord.root;
    is_dominant.then_some(function.key)
}

/// Returns whether the segment is a major or minor triad on `root`, in root position.
fn is_root_triad(segment: &KeySegment, root: Tpc) -> bool {
    let chord = segment.heard.chord;
    chord.root == root
        && matches!(chord.quality, Quality::Major | Quality::Minor)
        && segment.heard.bass_tpc() == root
}

/// Returns whether the segment is the key's tonic triad over its fifth, as a cadential six-four.
fn is_cadential_six_four(segment: &KeySegment, key: Key) -> bool {
    let chord = segment.heard.chord;
    segment.function.key == key
        && chord.root == key.tonic
        && matches!(chord.quality, Quality::Major | Quality::Minor)
        && segment.heard.bass_tpc() == dominant(key)
}

/// Returns whether `last` begins on a strong beat, or on a stronger beat than `before`.
fn is_strong_arrival(slices: &[Slice], last: &KeySegment, before: &KeySegment) -> bool {
    level(slices, last) >= STRONG_BEAT || level(slices, last) > level(slices, before)
}

fn dominant(key: Key) -> Tpc {
    key.tonic + 1
}

fn submediant(key: Key) -> Tpc {
    key.tpc_of(Degree { number: 6, alteration: 0 })
}

/// Returns the spelling of the highest note sounding in the slice.
pub(super) fn soprano(slice: &Slice) -> Option<Tpc> {
    slice.notes.iter().max_by_key(|note| note.midi).map(|note| note.tpc)
}

#[cfg(test)]
#[path = "detector_tests.rs"]
mod tests;
