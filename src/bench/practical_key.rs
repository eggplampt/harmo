//! The practical verdict on a label's key where full eq does not credit the label.

use super::equivalence::ExpertView;
use super::equivalence_detail::JudgedReading;
use crate::theory::key::Key;
use crate::theory::label::Label;

/// How a label's key stands against the expert's, the defensible relations in the order they are tried.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyVerdict {
    /// The expert's key, or one that key eq counts as the expert's.
    Same,
    /// The expert holds the label's key within the reach:
    /// the two place a change of key at different chords.
    /// Kostka, Payne and Almén (2023, p. 304) call finding the point of modulation
    /// "open to differing interpretations".
    Placement,
    /// Within the reach, the expert applies a chord to the tonic of the label's key,
    /// or the reading applies one to the tonic of the expert's key:
    /// one tonicizes where the other modulates (Kostka, Payne and Almén 2023, pp. 298, 312).
    Tonicization,
    /// The expert's tonic in the other mode. Kostka, Payne and Almén (2023, p. 298)
    /// do not count a change of mode as a change of key.
    Parallel,
    Unexplained,
}

/// Returns how the key of the reading's label at the frame stands against the expert's.
/// Both must give a label there. The reach is that of the pivot equivalence.
pub fn key_verdict(view: &ExpertView, reading: &JudgedReading, frame: usize) -> KeyVerdict {
    let (Some(label), Some(truth)) = (reading.labels[frame], view.labels[frame]) else {
        return KeyVerdict::Unexplained;
    };
    let reach = view.judging.pivot_frames;
    if view.is_key_credited_in(reading, frame) {
        KeyVerdict::Same
    } else if near(view.labels, frame, reach).any(|l| l.key == label.key) {
        KeyVerdict::Placement
    } else if is_tonicized_near(view.labels, label.key, (frame, reach))
        || is_tonicized_near(reading.labels, truth.key, (frame, reach))
    {
        KeyVerdict::Tonicization
    } else if label.key.tonic == truth.key.tonic {
        KeyVerdict::Parallel
    } else {
        KeyVerdict::Unexplained
    }
}

/// Reports whether some label within the reach of the frame, read in another key,
/// applies its chord to the tonic of `key`.
fn is_tonicized_near(labels: &[Option<Label>], key: Key, (frame, reach): (usize, usize)) -> bool {
    near(labels, frame, reach).any(|l| l.key != key && l.tonicized.is_some_and(|t| t.tonic == key.tonic))
}

/// Returns the labels within `reach` frames of the frame, on either side.
fn near(labels: &[Option<Label>], frame: usize, reach: usize) -> impl Iterator<Item = &Label> {
    let end = (frame + reach + 1).min(labels.len());
    labels[frame.saturating_sub(reach)..end].iter().flatten()
}

#[cfg(test)]
#[path = "practical_key_tests.rs"]
mod tests;
