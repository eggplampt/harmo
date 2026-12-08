use super::*;
use crate::pitch::tpc_from_name;
use crate::theory::chord::{Chord, Quality};

/// Returns a tonic label in the key named, major when the name is upper case.
fn tonic(name: &str) -> Option<Label> {
    let is_major = name.starts_with(|c: char| c.is_uppercase());
    let key = Key::parse(&name.to_uppercase(), if is_major { "major" } else { "minor" }).unwrap();
    let quality = if is_major { Quality::Major } else { Quality::Minor };
    let chord = Chord::new(tpc_from_name(&name.to_uppercase()).unwrap(), quality);
    Some(Label::new(key, None, chord, chord.root))
}

#[test]
fn a_right_key_has_no_origin() {
    let (expert, top) = ([tonic("C"), tonic("C")], [tonic("C"), tonic("C")]);
    assert_eq!(wrong_key_origin(&expert, &top, 1), None);
}

#[test]
fn the_origin_is_where_the_engine_moved_to_the_wrong_key() {
    let expert = [tonic("C"), tonic("C"), tonic("C"), tonic("C")];
    let top = [tonic("C"), tonic("G"), tonic("G"), tonic("G")];
    assert_eq!(wrong_key_origin(&expert, &top, 3), Some(1));
}

#[test]
fn the_origin_is_where_the_analyst_left_the_key_the_engine_holds() {
    let expert = [tonic("C"), tonic("C"), tonic("a"), tonic("a")];
    let top = [tonic("C"), tonic("C"), tonic("C"), tonic("C")];
    assert_eq!(wrong_key_origin(&expert, &top, 3), Some(2));
}

#[test]
fn unlabeled_frames_do_not_end_the_run() {
    let expert = [tonic("C"), tonic("C"), None, tonic("C")];
    let top = [tonic("C"), tonic("G"), tonic("G"), tonic("G")];
    assert_eq!(wrong_key_origin(&expert, &top, 3), Some(1));
}
