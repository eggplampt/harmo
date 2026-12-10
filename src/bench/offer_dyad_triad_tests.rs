use super::*;
use crate::pitch::tpc_from_name;

/// A chord in the key named over the bass named.
fn reading(key: (&str, &str), (root, quality): (&str, Quality), bass: &str) -> Label {
    let chord = Chord::new(tpc_from_name(root).unwrap(), quality);
    Label::new(Key::parse(key.0, key.1).unwrap(), None, chord, tpc_from_name(bass).unwrap())
}

/// The pitch classes of the notes named, one bit each.
fn sounding(names: &[&str]) -> u16 {
    names.iter().fold(0, |classes, name| classes | 1 << pitch_class(tpc_from_name(name).unwrap()))
}

const A_MAJOR: (&str, &str) = ("A", "major");
const A_MINOR: (&str, &str) = ("A", "minor");

#[test]
fn offers_the_tonic_six_four_beside_the_mediant_six_without_its_fifth() {
    let mediant = reading(A_MAJOR, ("C#", Quality::Minor), "E");
    let tonic = dyad_triad(&mediant, sounding(&["E", "C#"]), false);
    assert_eq!(tonic, Some(reading(A_MAJOR, ("A", Quality::Major), "E")));
}

#[test]
fn offers_the_supertonic_six_beside_the_subdominant_without_its_fifth() {
    let subdominant = reading(A_MAJOR, ("D", Quality::Major), "D");
    let supertonic = dyad_triad(&subdominant, sounding(&["D", "F#"]), false);
    assert_eq!(supertonic, Some(reading(A_MAJOR, ("B", Quality::Minor), "D")));
}

#[test]
fn offers_the_subdominant_beside_the_supertonic_six_without_its_root() {
    let supertonic = reading(A_MAJOR, ("B", Quality::Minor), "D");
    let subdominant = dyad_triad(&supertonic, sounding(&["D", "F#", "G#"]), false);
    assert_eq!(subdominant, Some(reading(A_MAJOR, ("D", Quality::Major), "D")));
}

#[test]
fn offers_the_leading_tone_six_in_minor_beside_the_supertonic_without_its_fifth() {
    let supertonic = reading(A_MINOR, ("B", Quality::Diminished), "B");
    let leading = dyad_triad(&supertonic, sounding(&["B", "D"]), false);
    assert_eq!(leading, Some(reading(A_MINOR, ("G#", Quality::Diminished), "B")));
}

#[test]
fn offers_nothing_where_the_other_triads_own_note_sounds() {
    let subdominant = reading(A_MAJOR, ("D", Quality::Major), "D");
    assert_eq!(dyad_triad(&subdominant, sounding(&["D", "F#", "B"]), false), None);
}

#[test]
fn offers_the_other_triad_where_its_own_note_sounds_if_asked() {
    let subdominant = reading(A_MAJOR, ("D", Quality::Major), "D");
    let supertonic = dyad_triad(&subdominant, sounding(&["D", "F#", "B"]), true);
    assert_eq!(supertonic, Some(reading(A_MAJOR, ("B", Quality::Minor), "D")));
}

#[test]
fn offers_nothing_where_the_whole_triad_sounds() {
    let subdominant = reading(A_MAJOR, ("D", Quality::Major), "D");
    assert_eq!(dyad_triad(&subdominant, sounding(&["D", "F#", "A"]), true), None);
}

#[test]
fn offers_nothing_where_the_bass_and_the_note_above_are_a_fifth_apart() {
    let subdominant = reading(A_MAJOR, ("D", Quality::Major), "D");
    assert_eq!(dyad_triad(&subdominant, sounding(&["D", "A"]), true), None);
}

#[test]
fn offers_nothing_where_the_other_triad_is_not_in_the_key() {
    let dominant = reading(A_MINOR, ("E", Quality::Major), "E");
    assert_eq!(dyad_triad(&dominant, sounding(&["E", "G#"]), true), None);
}
