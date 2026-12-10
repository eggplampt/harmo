use super::*;
use crate::engine::model::{Function, KeyHypothesisId, Reading};
use crate::pitch::tpc_from_name;
use crate::theory::chord::{Chord, Quality};
use crate::theory::label::Label;

fn key(tonic: &str) -> Key {
    Key::parse(tonic, "major").unwrap()
}

/// A segment from `start` to `end` quarter notes reading the major triad on `root` in the key on `tonic`.
fn segment((start, end): (f64, f64), tonic: &str, root: &str) -> SegmentReading {
    let chord = Chord::new(tpc_from_name(root).unwrap(), Quality::Major);
    let function = Function::diatonic(key(tonic));
    SegmentReading {
        slices: (0, 1),
        start,
        end,
        reading: Reading { chord, function },
        label: Label::new(key(tonic), None, chord, chord.root),
        hypothesis: KeyHypothesisId::new(0),
    }
}

#[test]
fn a_key_held_within_eight_quarter_notes_before_the_moment_is_near() {
    let segments = [segment((0.0, 4.0), "C", "C"), segment((4.0, 20.0), "G", "D")];
    assert_eq!(near_keys(&segments, 11.0), vec![key("C"), key("G")]);
}

#[test]
fn a_key_held_more_than_eight_quarter_notes_before_the_moment_is_not_near() {
    let segments = [segment((0.0, 2.0), "C", "C"), segment((2.0, 20.0), "G", "D")];
    assert_eq!(near_keys(&segments, 11.0), vec![key("G")]);
}

#[test]
fn a_key_heard_since_the_moment_is_near() {
    let segments = [segment((0.0, 14.0), "C", "C"), segment((14.0, 16.0), "F", "F")];
    assert_eq!(near_keys(&segments, 10.0), vec![key("C"), key("F")]);
}
