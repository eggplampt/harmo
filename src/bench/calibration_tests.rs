use super::*;
use crate::pitch::tpc_from_name;
use crate::theory::chord::{Chord, Quality};

fn label(key: &str, root: &str) -> Label {
    let chord = Chord::new(tpc_from_name(root).unwrap(), Quality::Major);
    Label::new(Key::parse(key, "major").unwrap(), None, chord, chord.root)
}

/// The best reading, G in C, then G in G at a gap of 0.7 and F in C at a gap of 5.
fn held() -> GappedReadings {
    GappedReadings {
        joint: vec![(label("C", "G"), 0.0), (label("G", "G"), 0.7), (label("C", "F"), 5.0)],
        keys: vec![(label("C", "G").key, 0.0), (label("G", "G").key, 0.7)],
        chords: vec![(ChordName::of(&label("C", "G")), 0.0), (ChordName::of(&label("C", "F")), 5.0)],
    }
}

/// One frame on which the main analyst reads G in G.
fn calibrated() -> Calibration {
    let mut calibration = Calibration::default();
    calibration.add_frame(&held(), &label("G", "G"));
    calibration
}

#[test]
fn a_gap_of_zero_has_a_band_of_its_own() {
    assert_eq!(band_of(0.0), Some(0));
}

#[test]
fn a_band_includes_its_upper_end() {
    assert_eq!(band_of(0.5), Some(1));
}

#[test]
fn a_small_gap_falls_in_the_first_band_after_zero() {
    assert_eq!(band_of(0.01), Some(1));
}

#[test]
fn a_gap_beyond_the_reach_has_no_band() {
    assert_eq!(band_of(8.5), None);
}

#[test]
fn readings_are_counted_in_the_band_of_their_gap() {
    assert_eq!(calibrated().lists[0].readings, [1, 0, 1, 0, 0, 0, 1, 0]);
}

#[test]
fn a_whole_reading_matches_on_the_roman_numeral() {
    assert_eq!(calibrated().lists[0].matching, [0, 0, 1, 0, 0, 0, 0, 0]);
}

#[test]
fn a_chord_matches_whatever_its_key() {
    assert_eq!(calibrated().lists[2].matching[0], 1);
}

#[test]
fn merging_adds_frames_and_counts() {
    let mut merged = calibrated();
    merged.merge(&calibrated());
    assert_eq!((merged.frames, merged.lists[1].matching[2]), (2, 2));
}
