//! Finds the notes a listener still holds in mind after they stop sounding:
//! a released note is kept until its voice strikes a note that replaces it, or until it is too old.

use super::model::{Offset, Score};
use super::slicing::Slice;
use crate::pitch::{Tpc, pitch_class};
use serde::Serialize;

const EPSILON: f64 = 1e-6;

/// A note that has stopped sounding but is still heard as part of the harmony.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct RetainedNote {
    pub tpc: Tpc,
    pub midi: i32,
    /// When the note was struck.
    pub onset: Offset,
    /// When the note stopped sounding.
    pub released: Offset,
    /// True when the note was the lowest sounding as it stopped.
    pub was_bass: bool,
}

/// How long a released note is kept and what replaces it.
#[derive(Clone, Copy, Debug)]
pub struct Retention {
    /// The longest time a note is kept after its release, in quarter notes.
    pub span: Offset,
    /// A later note of the same voice replaces it when it lies within this many semitones.
    pub register: i32,
}

/// Returns, for each slice, the notes released before it and still kept at its start,
/// leaving out any whose pitch class sounds in the slice.
pub fn retained_notes(score: &Score, slices: &[Slice], retention: Retention) -> Vec<Vec<RetainedNote>> {
    let mut retained = vec![Vec::new(); slices.len()];
    for (index, note) in score.notes.iter().enumerate() {
        let released = note.onset + note.duration;
        let until = replacement_time(score, index, retention).min(released + retention.span);
        let first = slices.partition_point(|s| s.start < released - EPSILON);
        let was_bass =
            first.checked_sub(1).and_then(|i| slices[i].bass()).is_some_and(|b| b.midi == note.midi);
        for (slice, kept) in slices[first..].iter().zip(&mut retained[first..]) {
            if slice.start >= until - EPSILON {
                break;
            }
            let sounds = slice.notes.iter().any(|n| pitch_class(n.tpc) == pitch_class(note.tpc));
            if !sounds {
                kept.push(RetainedNote {
                    tpc: note.tpc,
                    midi: note.midi,
                    onset: note.onset,
                    released,
                    was_bass,
                });
            }
        }
    }
    retained
}

/// Returns when a note of the same voice, struck at or after the note's release,
/// first lies within the register that replaces it, or infinity if none does.
fn replacement_time(score: &Score, index: usize, retention: Retention) -> Offset {
    let note = &score.notes[index];
    let released = note.onset + note.duration;
    let replaces = |other: &&crate::score::model::Note| {
        other.part == note.part
            && other.voice == note.voice
            && other.onset >= released - EPSILON
            && !other.tied_from_previous
            && (other.midi - note.midi).abs() <= retention.register
    };
    score.notes.iter().filter(replaces).map(|n| n.onset).fold(f64::INFINITY, f64::min)
}
