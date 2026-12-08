use super::*;
use crate::pitch::tpc_from_name;
use crate::theory::chord::{Chord, Quality};
use crate::theory::key::Key;

fn label(root: &str) -> Label {
    let chord = Chord::new(tpc_from_name(root).unwrap(), Quality::Major);
    Label::new(Key::parse("C", "major").unwrap(), None, chord, chord.root)
}

/// Two paths over three slices: the first reads I, I, then V; the second reads I throughout.
fn readings() -> [Readings; 2] {
    let (tonic, dominant) = (label("C"), label("G"));
    let first = vec![Some((tonic, (0, 2))), Some((tonic, (0, 2))), Some((dominant, (2, 3)))];
    [first, vec![Some((tonic, (0, 3))); 3]]
}

#[test]
fn a_slice_read_the_same_in_a_segment_of_other_slices_is_alike_with_another_span() {
    assert_eq!(relation(&readings(), 0, 1), "alike, other span");
}

#[test]
fn a_slice_read_otherwise_differs() {
    assert_eq!(relation(&readings(), 1, 2), "differs");
}

#[test]
fn a_hook_is_named_without_its_layer() {
    assert_eq!(hook_name("chord_bass_rival"), "bass_rival");
}
