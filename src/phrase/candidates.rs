//! Finds the moments at which a phrase may end, with what the score and the cadences say about each:
//! every onset of a melody note, taken as the highest sounding note, and every cadence's arrival.

use super::LOOK_AHEAD;
use crate::cadence::Cadence;
use crate::score::slicing::Slice;

/// A moment at which a phrase may end.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub slice: usize,
    pub time: f64,
    /// The gap after the melody note that begins here, if one does.
    pub gap: Option<Gap>,
    /// The cadence that arrives here, if one does.
    pub cadence: Option<Cadence>,
    /// Whether the melody note that begins here is the last before a fermata ends.
    pub has_fermata: bool,
    /// The time from here to the next barline, which places a phrase that begins here in the bar.
    pub before_barline: f64,
}

/// The gap after a melody note, as heard by `LOOK_AHEAD` quarter notes after its onset.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gap {
    /// The time from the note's onset to the next note's onset.
    pub onset_interval: f64,
    /// The part of that time in which the note no longer sounds.
    pub rest: f64,
    /// The mean time between onsets of the melody notes before this one.
    pub mean_interval: f64,
}

impl Gap {
    /// The gap relative to the mean interval: 1 for a note as long as usual, followed by no rest.
    pub fn score(&self) -> f64 {
        (self.onset_interval + self.rest) / self.mean_interval
    }
}

/// Returns the candidates of a piece in time order.
pub fn candidates(slices: &[Slice], cadences: &[Cadence]) -> Vec<Candidate> {
    let notes = melody_notes(slices);
    let barlines = next_barlines(slices);
    let mut at: Vec<usize> =
        notes.iter().map(|&(slice, _)| slice).chain(cadences.iter().map(|c| c.slice)).collect();
    at.sort_unstable();
    at.dedup();
    let candidate = |index: usize| {
        let note = notes.binary_search_by_key(&index, |&(slice, _)| slice).ok().map(|n| notes[n].1);
        Candidate {
            slice: index,
            time: slices[index].start,
            gap: note.flatten(),
            cadence: cadences.iter().find(|c| c.slice == index).copied(),
            has_fermata: false,
            before_barline: barlines[index] - slices[index].start,
        }
    };
    let mut found: Vec<Candidate> = at.into_iter().map(candidate).collect();
    mark_fermatas(&mut found, slices);
    found
}

/// Returns whether the highest sounding note of the slice begins with it.
fn is_onset(slice: &Slice) -> bool {
    slice.notes.last().is_some_and(|note| note.attacked)
}

/// Returns each slice where a melody note begins, with the gap after the note. The first note has none,
/// since no interval precedes it to compare with.
fn melody_notes(slices: &[Slice]) -> Vec<(usize, Option<Gap>)> {
    let onsets: Vec<usize> = (0..slices.len()).filter(|&i| is_onset(&slices[i])).collect();
    let end = slices.last().map_or(0.0, |s| s.start + s.duration);
    let mut gaps = Vec::with_capacity(onsets.len());
    let mut interval_sum = 0.0;
    for (n, &at) in onsets.iter().enumerate() {
        let onset = slices[at].start;
        let horizon = onset + LOOK_AHEAD;
        let next = onsets.get(n + 1).map_or(end, |&i| slices[i].start).min(horizon);
        let release = release_time(slices, at, end).min(horizon);
        let rest = (next - release).max(0.0);
        let gap = (n > 0).then(|| Gap {
            onset_interval: next - onset,
            rest,
            mean_interval: interval_sum / n as f64,
        });
        gaps.push((at, gap));
        interval_sum += onsets.get(n + 1).map_or(end, |&i| slices[i].start) - onset;
    }
    gaps
}

/// Returns when the highest note attacked at slice `at` stops sounding.
fn release_time(slices: &[Slice], at: usize, end: f64) -> f64 {
    let Some(midi) = slices[at].notes.last().map(|note| note.midi) else { return slices[at].start };
    let held = |slice: &Slice| slice.notes.iter().any(|note| note.midi == midi && !note.attacked);
    let later = slices[at + 1..].iter().position(|slice| !held(slice));
    later.map_or(end, |offset| slices[at + 1 + offset].start)
}

/// Returns, for each slice, the time of the first barline after its start.
fn next_barlines(slices: &[Slice]) -> Vec<f64> {
    let end = slices.last().map_or(0.0, |s| s.start + s.duration);
    let mut barlines = vec![end; slices.len()];
    for index in (0..slices.len().saturating_sub(1)).rev() {
        let next = &slices[index + 1];
        barlines[index] =
            if next.measure != slices[index].measure { next.start } else { barlines[index + 1] };
    }
    barlines
}

/// Marks the last melody note before each fermata ends. `Slice::phrase` counts the fermatas ended by
/// each slice's start.
fn mark_fermatas(found: &mut [Candidate], slices: &[Slice]) {
    for index in 1..slices.len() {
        if slices[index].phrase > slices[index - 1].phrase {
            let before = found.partition_point(|c| c.slice < index);
            let last_note = found[..before].iter_mut().rev().find(|c| is_onset(&slices[c.slice]));
            if let Some(candidate) = last_note {
                candidate.has_fermata = true;
            }
        }
    }
}

#[cfg(test)]
#[path = "candidates_tests.rs"]
mod tests;
