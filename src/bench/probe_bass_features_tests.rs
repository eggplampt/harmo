use super::*;
use crate::engine::test_layers::chord_segment;
use crate::pitch::tpc_from_name;
use crate::score::slicing::SliceNote;
use crate::theory::chord::{Chord, Quality};
use crate::theory::key::Key;

/// A slice of one quarter note sounding the given notes (name, MIDI number), all attacked.
fn slice(start: f64, metric_level: u8, notes: &[(&str, i32)]) -> Slice {
    let note = |&(name, midi): &(&str, i32)| SliceNote {
        tpc: tpc_from_name(name).unwrap(),
        midi,
        attacked: true,
        onset_level: metric_level,
        part: 0,
        melody: false,
    };
    let notes = notes.iter().map(note).collect();
    Slice {
        start,
        duration: 1.0,
        notes,
        measure: 0,
        metric_level,
        phrase: 0,
        key_signature: None,
        replaces_ending: None,
    }
}

/// C major in C over the given bass.
fn tonic(bass: &str) -> Label {
    let chord = Chord::new(tpc_from_name("C").unwrap(), Quality::Major);
    Label::new(Key::parse("C", "major").unwrap(), None, chord, tpc_from_name(bass).unwrap())
}

/// I6 struck on E3 on a downbeat, then undercut by C3 off the beat; the engine reads I.
fn undercut_slices() -> Vec<Slice> {
    vec![slice(0.0, 4, &[("E", 52), ("G", 67)]), slice(1.0, 1, &[("C", 48), ("G", 67)])]
}

fn site(slices: &[Slice]) -> ErrorSite<'_> {
    let segment = chord_segment(tonic("C").chord());
    ErrorSite {
        slices,
        expert: (tonic("E"), (0, slices.len())),
        engine: (tonic("C"), (0, slices.len()), segment),
    }
}

#[test]
fn an_analyst_bass_struck_and_then_undercut_is_classed_so() {
    let slices = undercut_slices();
    assert_eq!(bass_in_span(&site(&slices)), "struck, then undercut by a chord tone");
}

#[test]
fn an_undercut_names_the_members_the_level_and_the_analysts_side() {
    let slices = undercut_slices();
    assert_eq!(
        undercut(&site(&slices)),
        "third by root, off the beat, analyst struck, struck longer, struck on a beat, within an octave"
    );
}

#[test]
fn an_analyst_bass_that_is_never_lowest_is_classed_so() {
    let slices = [slice(0.0, 4, &[("C", 48), ("E", 64)])];
    assert_eq!(bass_in_span(&site(&slices)), "expert bass never lowest, sounds above");
}

#[test]
fn the_onset_names_whose_bass_sounds_lowest() {
    let slices = [slice(0.0, 4, &[("C", 48), ("E", 64)])];
    assert_eq!(onset_lowest(&site(&slices)), "engine bass, attacked");
}
