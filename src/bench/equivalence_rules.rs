//! The tests that decide whether two Roman numeral labels are notational equivalents.
//!
//! Each test compares the engine's label with one expert label.
//! None of them credits a genuinely different reading, such as a pedal six-four read as V,
//! or a relative or parallel key.

use crate::pitch::pitch_class;
use crate::theory::chord::Quality;
use crate::theory::diatonic::is_diatonic;
use crate::theory::key::Key;
use crate::theory::label::Label;

/// Reports whether two labels name a triad and its own seventh chord on the same root,
/// in the same key, with the same tonicization and the same bass note, such as V and V7.
pub fn is_triad_and_its_seventh(a: &Label, b: &Label) -> bool {
    let is_pair = |triad: &Label, seventh: &Label| seventh.quality.triad() == Some(triad.quality);
    let same_chord_place = a.key == b.key && a.tonicized == b.tonicized && a.root == b.root;
    same_chord_place && (is_pair(a, b) || is_pair(b, a)) && pitch_class(a.bass()) == pitch_class(b.bass())
}

/// Reports whether an applied chord X/Y in one key names the same chord as the other label,
/// which is X in the key that Y stands for, such as V/V in C and V in G.
/// Exactly one of the labels must be applied: two plain labels in different keys never match,
/// and neither do the same chord applied from two keys (V/V in C against V/IV in D),
/// which are readings in different keys.
/// A label applied to its own tonic in the other mode, such as VI/i in a major key,
/// is how some analysts write mixture, and matching it would credit a reading in the parallel key,
/// so it is left out.
pub fn is_applied_in_other_key(a: &Label, b: &Label) -> bool {
    let is_applied = |l: &Label| l.tonicized.is_some_and(|t| t.tonic != l.key.tonic);
    let is_applied = (is_applied(a) != is_applied(b)) && !is_parallel_mixture(a) && !is_parallel_mixture(b);
    let same_chord = a.root == b.root && a.quality == b.quality && a.inversion == b.inversion;
    is_applied && same_chord && a.reference_key() == b.reference_key()
}

/// Reports whether one label writes the tonic triad of a key it tonicizes relative to that key,
/// such as I/V or i/ii in C, and the other names the same chord as a diatonic chord of the same key, V or ii.
/// Textbook usage writes the chord that a secondary function tonicizes by its own numeral in the key,
/// V7/vi then vi (Kostka, Payne and Almén 2023, p. 256), and Kostka, Payne and Almén write
/// V65/IV then IV as "equally correct" with V65 then I under a bracket for the key of IV (pp. 288–289).
/// The caller must check that a chord leading into that key comes first
/// ([`super::equivalence_tonicization::entered_areas`]): without one
/// the expert hears the chord as already in the new key before anything in the music turns there.
/// Only the tonic is credited. Another chord written relative to the key says what it does there,
/// such as IV/V, the subdominant of the key of V, which the plain numeral, I, names as the main tonic;
/// and the chord on its sixth degree after its dominant, such as vi/V, is a secondary function of its own,
/// the deceptive resolution (pp. 286–287).
/// Left out too are a chord with a note outside the key, which a plain numeral would name as another chord,
/// a label applied to its own tonic in the other mode, which is how some analysts write mixture,
/// and the tonic six-four, which may be a cadential six-four decorating the area's dominant (p. 135),
/// as in the tonicized area of p. 278.
pub fn is_tonicized_chord_in_its_key(a: &Label, b: &Label) -> bool {
    let (area, plain) = match (a.tonicized, b.tonicized) {
        (Some(_), None) => (a, b),
        (None, Some(_)) => (b, a),
        _ => return false,
    };
    let Some(tonicized) = area.tonicized else {
        return false;
    };
    let is_six_four = area.quality.triad().is_none() && area.inversion == 2;
    let same_chord =
        area.root == plain.root && area.quality == plain.quality && area.inversion == plain.inversion;
    area.key == plain.key
        && tonicized.tonic != area.key.tonic
        && area.root == tonicized.tonic
        && !is_six_four
        && same_chord
        && is_diatonic(area.chord(), area.key)
}

/// Reports whether a chord applied to a key is its dominant or its leading-tone chord,
/// on the degree a fifth above its tonic or the leading tone.
pub fn is_secondary_function(label: &Label, tonicized: Key) -> bool {
    label.root == tonicized.tonic + 1 || label.root == tonicized.tonic + 5
}

/// Reports whether two labels apply the same leading-tone chord to the same target root in one key,
/// differing only in the target's mode, such as viio7/V and viio7/v.
/// The two name the same pitches, and Kostka, Payne and Almén (2023, p. 297) use these chords
/// to tonicize major or minor triads alike; a half-diminished seventh is left out, since "the viiø7/ may
/// tonicize only major triads" (p. 297).
pub fn is_leading_tone_chord_of_either_mode(a: &Label, b: &Label) -> bool {
    let (Some(target), Some(other)) = (a.tonicized, b.tonicized) else {
        return false;
    };
    let same_chord = a.root == b.root && a.quality == b.quality && a.inversion == b.inversion;
    let is_leading_tone =
        matches!(a.quality, Quality::Diminished | Quality::DiminishedSeventh) && a.root == target.tonic + 5;
    a.key == b.key
        && target.tonic == other.tonic
        && target.mode != other.mode
        && same_chord
        && is_leading_tone
}

/// Reports whether one label is a dominant seventh
/// on the fifth degree and the other the leading-tone triad of the same key and tonicization,
/// while the dominant's root is not sounding (`sounding` holds one bit per pitch class).
/// The two must share a bass, unless the dominant seventh is written in root position:
/// with its root silent, that figure names the implied root rather than a sounding bass.
/// With the root absent, the two name the same sounding pitches.
/// A leading-tone seventh chord adds the dominant's ninth,
/// so it names another chord and is not matched.
pub fn is_rootless_dominant(a: &Label, b: &Label, sounding: u16) -> bool {
    let (dominant, leading) = match (is_dominant_seventh(a), is_dominant_seventh(b)) {
        (true, false) => (a, b),
        (false, true) => (b, a),
        _ => return false,
    };
    let same_place = a.key == b.key && a.tonicized == b.tonicized;
    let root_is_silent = sounding & (1 << pitch_class(dominant.root)) == 0;
    same_place
        && is_leading_tone_chord(leading)
        && (pitch_class(a.bass()) == pitch_class(b.bass()) || dominant.bass() == dominant.root)
        && root_is_silent
}

/// Reports whether one label is the dominant triad or seventh chord
/// and the other a leading-tone triad or seventh chord of the same key and tonicization,
/// in any inversions: two spellings of one dominant function, such as V7 and viio7.
/// Kostka, Payne and Almén (2023, p. 102) say that moving between the two
/// "is not considered to be a 'progression' at all", since they share the dominant function.
pub fn is_dominant_and_leading_tone_chord(a: &Label, b: &Label) -> bool {
    let is_pair =
        |dominant: &Label, leading: &Label| is_dominant(dominant) && is_leading_tone_family(leading);
    a.key == b.key && a.tonicized == b.tonicized && (is_pair(a, b) || is_pair(b, a))
}

pub(super) fn is_dominant(label: &Label) -> bool {
    matches!(label.quality, Quality::Major | Quality::DominantSeventh)
        && label.root == label.reference_key().tonic + 1
}

/// Reports whether the label is viio, viio7 or viiø7.
pub(super) fn is_leading_tone_family(label: &Label) -> bool {
    matches!(label.quality, Quality::Diminished | Quality::DiminishedSeventh | Quality::HalfDiminishedSeventh)
        && label.root == label.reference_key().tonic + 5
}

fn is_parallel_mixture(label: &Label) -> bool {
    label.tonicized.is_some_and(|t| t.tonic == label.key.tonic && t.mode != label.key.mode)
}

fn is_dominant_seventh(label: &Label) -> bool {
    label.quality == Quality::DominantSeventh && label.root == label.reference_key().tonic + 1
}

/// Reports whether the label is viio: a diminished triad on the leading tone,
/// which lies five fifths above the tonic in either mode.
fn is_leading_tone_chord(label: &Label) -> bool {
    label.quality == Quality::Diminished && label.root == label.reference_key().tonic + 5
}

/// Reports whether the label is a tonic triad in second inversion, such as I64,
/// which may be a cadential six-four (Kostka, Payne and Almén 2023, p. 135).
pub fn is_tonic_six_four(label: &Label) -> bool {
    label.root == label.reference_key().tonic && label.inversion == 2 && label.quality.triad().is_none()
}

/// Reports whether two labels agree on everything but the inversion.
pub fn is_same_but_inversion(a: &Label, b: &Label) -> bool {
    Label { inversion: 0, ..*a } == Label { inversion: 0, ..*b }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::{Tpc, tpc_from_name};
    use crate::theory::chord::Chord;
    use crate::theory::key::Key;

    fn tpc(name: &str) -> Tpc {
        tpc_from_name(name).unwrap()
    }

    fn key(name: &str) -> Key {
        let mode = if name.chars().next().unwrap().is_uppercase() { "major" } else { "minor" };
        Key::parse(&name.to_uppercase(), mode).unwrap()
    }

    /// A label in `key`, tonicizing `tonicized` if given, of the chord on `root` with `bass`.
    fn label(key_name: &str, tonicized: Option<&str>, chord: (&str, Quality), bass: &str) -> Label {
        let chord = Chord::new(tpc(chord.0), chord.1);
        Label::new(key(key_name), tonicized.map(key), chord, tpc(bass))
    }

    fn pitch_classes(names: &[&str]) -> u16 {
        names.iter().fold(0, |mask, name| mask | 1 << pitch_class(tpc(name)))
    }

    const V: (&str, Quality) = ("G", Quality::Major);
    const V7: (&str, Quality) = ("G", Quality::DominantSeventh);
    const VIIO: (&str, Quality) = ("B", Quality::Diminished);
    const V_OF_IV: (&str, Quality) = ("C", Quality::Major);

    #[test]
    fn a_triad_and_its_seventh_on_the_same_bass_pair() {
        assert!(is_triad_and_its_seventh(&label("C", None, V, "G"), &label("C", None, V7, "G")));
    }

    #[test]
    fn a_seventh_in_the_bass_does_not_pair_with_the_triad() {
        assert!(!is_triad_and_its_seventh(&label("C", None, V, "G"), &label("C", None, V7, "F")));
    }

    #[test]
    fn a_major_triad_does_not_pair_with_a_minor_seventh_chord() {
        let minor_seventh = ("G", Quality::MinorSeventh);
        assert!(!is_triad_and_its_seventh(&label("C", None, V, "G"), &label("C", None, minor_seventh, "G")));
    }

    #[test]
    fn a_triad_and_its_seventh_in_different_keys_do_not_pair() {
        assert!(!is_triad_and_its_seventh(&label("C", None, V, "G"), &label("G", None, V7, "G")));
    }

    #[test]
    fn an_applied_dominant_matches_the_dominant_of_its_target_key() {
        let d = ("D", Quality::Major);
        assert!(is_applied_in_other_key(&label("C", Some("G"), d, "D"), &label("G", None, d, "D")));
    }

    #[test]
    fn an_applied_leading_tone_chord_matches_its_minor_target_key() {
        let viio7 = ("C#", Quality::DiminishedSeventh);
        assert!(is_applied_in_other_key(&label("C", Some("d"), viio7, "C#"), &label("d", None, viio7, "C#")));
    }

    #[test]
    fn an_applied_chord_does_not_match_the_target_key_of_the_other_mode() {
        let d = ("D", Quality::Major);
        assert!(!is_applied_in_other_key(&label("C", Some("G"), d, "D"), &label("g", None, d, "D")));
    }

    #[test]
    fn a_key_area_label_matches_the_tonic_of_its_key() {
        let i64_of_v = ("G", Quality::Major);
        assert!(is_applied_in_other_key(
            &label("C", Some("G"), i64_of_v, "D"),
            &label("G", None, i64_of_v, "D")
        ));
    }

    #[test]
    fn the_same_applied_chord_from_two_keys_does_not_match() {
        let d = ("D", Quality::Major);
        assert!(!is_applied_in_other_key(&label("C", Some("G"), d, "D"), &label("D", Some("G"), d, "D")));
    }

    #[test]
    fn mixture_written_as_applied_to_the_tonic_does_not_match_the_parallel_key() {
        let vi = ("E-", Quality::Major);
        assert!(!is_applied_in_other_key(&label("G", Some("g"), vi, "E-"), &label("g", None, vi, "E-")));
    }

    #[test]
    fn two_plain_labels_in_different_keys_do_not_match() {
        assert!(!is_applied_in_other_key(&label("C", None, V, "G"), &label("G", None, V, "G")));
    }

    #[test]
    fn an_applied_chord_needs_the_same_inversion() {
        let d = ("D", Quality::Major);
        assert!(!is_applied_in_other_key(&label("C", Some("G"), d, "F#"), &label("G", None, d, "D")));
    }

    #[test]
    fn the_tonic_of_a_tonicized_area_matches_the_same_chord_in_the_key() {
        let a_minor = ("A", Quality::Minor);
        assert!(is_tonicized_chord_in_its_key(
            &label("G", Some("a"), a_minor, "A"),
            &label("G", None, a_minor, "A")
        ));
    }

    #[test]
    fn the_tonic_of_a_tonicized_key_written_first_matches_the_same_chord_in_the_key() {
        assert!(is_tonicized_chord_in_its_key(&label("C", None, V, "B"), &label("C", Some("G"), V, "B")));
    }

    #[test]
    fn the_subdominant_of_a_tonicized_key_does_not_match_the_main_tonic() {
        let c_major = ("C", Quality::Major);
        assert!(!is_tonicized_chord_in_its_key(
            &label("C", Some("G"), c_major, "C"),
            &label("C", None, c_major, "C")
        ));
    }

    #[test]
    fn the_supertonic_of_a_tonicized_key_does_not_match_the_submediant() {
        let a_minor = ("A", Quality::Minor);
        assert!(!is_tonicized_chord_in_its_key(
            &label("C", None, a_minor, "C"),
            &label("C", Some("G"), a_minor, "C")
        ));
    }

    #[test]
    fn a_deceptive_resolution_in_a_tonicized_key_does_not_match_the_plain_chord() {
        let e_minor = ("E", Quality::Minor);
        assert!(!is_tonicized_chord_in_its_key(
            &label("C", Some("G"), e_minor, "E"),
            &label("C", None, e_minor, "E")
        ));
    }

    #[test]
    fn an_applied_dominant_does_not_match_a_diatonic_chord_on_its_root() {
        assert!(!is_tonicized_chord_in_its_key(
            &label("C", Some("F"), V_OF_IV, "C"),
            &label("C", None, V_OF_IV, "C")
        ));
    }

    #[test]
    fn a_tonicized_area_chord_in_another_key_does_not_match() {
        let a_minor = ("A", Quality::Minor);
        assert!(!is_tonicized_chord_in_its_key(
            &label("G", Some("a"), a_minor, "A"),
            &label("C", None, a_minor, "A")
        ));
    }

    #[test]
    fn a_tonicized_area_chord_needs_the_same_inversion() {
        let a_minor = ("A", Quality::Minor);
        assert!(!is_tonicized_chord_in_its_key(
            &label("G", Some("a"), a_minor, "C"),
            &label("G", None, a_minor, "A")
        ));
    }

    #[test]
    fn a_six_four_of_a_tonicized_area_does_not_match_the_plain_six_four() {
        assert!(!is_tonicized_chord_in_its_key(&label("C", Some("G"), V, "D"), &label("C", None, V, "D")));
    }

    #[test]
    fn mixture_written_as_applied_to_the_tonic_does_not_match_the_plain_chord() {
        let vi = ("E-", Quality::Major);
        assert!(!is_tonicized_chord_in_its_key(
            &label("G", Some("g"), vi, "E-"),
            &label("G", None, vi, "E-")
        ));
    }

    #[test]
    fn a_leading_tone_seventh_matches_the_same_chord_applied_to_the_other_mode() {
        let viio7 = ("F#", Quality::DiminishedSeventh);
        assert!(is_leading_tone_chord_of_either_mode(
            &label("C", Some("G"), viio7, "F#"),
            &label("C", Some("g"), viio7, "F#")
        ));
    }

    #[test]
    fn a_leading_tone_triad_matches_the_same_chord_applied_to_the_other_mode() {
        let viio = ("C#", Quality::Diminished);
        assert!(is_leading_tone_chord_of_either_mode(
            &label("C", Some("d"), viio, "E"),
            &label("C", Some("D"), viio, "E")
        ));
    }

    #[test]
    fn a_half_diminished_seventh_does_not_match_the_same_chord_applied_to_the_minor_mode() {
        let half_diminished = ("F#", Quality::HalfDiminishedSeventh);
        assert!(!is_leading_tone_chord_of_either_mode(
            &label("C", Some("G"), half_diminished, "F#"),
            &label("C", Some("g"), half_diminished, "F#")
        ));
    }

    #[test]
    fn a_leading_tone_chord_needs_the_same_inversion_in_both_modes() {
        let viio7 = ("F#", Quality::DiminishedSeventh);
        assert!(!is_leading_tone_chord_of_either_mode(
            &label("C", Some("G"), viio7, "F#"),
            &label("C", Some("g"), viio7, "A")
        ));
    }

    #[test]
    fn a_dominant_applied_to_either_mode_is_not_a_leading_tone_chord() {
        let d7 = ("D", Quality::DominantSeventh);
        assert!(!is_leading_tone_chord_of_either_mode(
            &label("C", Some("G"), d7, "D"),
            &label("C", Some("g"), d7, "D")
        ));
    }

    #[test]
    fn a_leading_tone_chord_of_either_mode_needs_the_same_key() {
        let viio7 = ("F#", Quality::DiminishedSeventh);
        assert!(!is_leading_tone_chord_of_either_mode(
            &label("C", Some("G"), viio7, "F#"),
            &label("D", Some("g"), viio7, "F#")
        ));
    }

    #[test]
    fn a_rootless_dominant_seventh_matches_the_leading_tone_triad() {
        let sounding = pitch_classes(&["D", "F", "B"]);
        assert!(is_rootless_dominant(&label("C", None, V7, "D"), &label("C", None, VIIO, "D"), sounding));
    }

    #[test]
    fn a_sounding_dominant_root_rules_out_the_rootless_reading() {
        let sounding = pitch_classes(&["D", "F", "B", "G"]);
        assert!(!is_rootless_dominant(&label("C", None, V7, "D"), &label("C", None, VIIO, "D"), sounding));
    }

    #[test]
    fn a_rootless_dominant_needs_the_same_bass() {
        let sounding = pitch_classes(&["D", "F", "B"]);
        assert!(!is_rootless_dominant(&label("C", None, V7, "B"), &label("C", None, VIIO, "D"), sounding));
    }

    #[test]
    fn a_root_position_dominant_with_its_root_silent_matches_any_leading_tone_inversion() {
        let sounding = pitch_classes(&["D", "F", "B"]);
        assert!(is_rootless_dominant(&label("C", None, V7, "G"), &label("C", None, VIIO, "D"), sounding));
    }

    #[test]
    fn a_dominant_seventh_does_not_match_a_diminished_seventh() {
        let (v7, viio7) = (V7, ("B", Quality::DiminishedSeventh));
        let sounding = pitch_classes(&["B", "D", "F", "A-"]);
        assert!(!is_rootless_dominant(&label("c", None, v7, "B"), &label("c", None, viio7, "B"), sounding));
    }

    #[test]
    fn a_rootless_dominant_matches_the_leading_tone_triad_in_minor() {
        let sounding = pitch_classes(&["B", "D", "F"]);
        assert!(is_rootless_dominant(&label("c", None, V7, "B"), &label("c", None, VIIO, "B"), sounding));
    }

    #[test]
    fn a_rootless_dominant_needs_the_same_tonicization() {
        let sounding = pitch_classes(&["D", "F", "B"]);
        assert!(!is_rootless_dominant(
            &label("C", None, V7, "D"),
            &label("F", Some("C"), VIIO, "D"),
            sounding
        ));
    }

    #[test]
    fn a_dominant_seventh_and_the_leading_tone_seventh_are_one_dominant() {
        let viio7 = ("B", Quality::DiminishedSeventh);
        assert!(is_dominant_and_leading_tone_chord(
            &label("c", None, V7, "G"),
            &label("c", None, viio7, "D")
        ));
    }

    #[test]
    fn a_dominant_triad_and_the_leading_tone_triad_are_one_dominant() {
        assert!(is_dominant_and_leading_tone_chord(&label("C", None, VIIO, "D"), &label("C", None, V, "B")));
    }

    #[test]
    fn a_half_diminished_leading_tone_seventh_is_one_dominant_with_v() {
        let viio7 = ("B", Quality::HalfDiminishedSeventh);
        assert!(is_dominant_and_leading_tone_chord(&label("C", None, V, "G"), &label("C", None, viio7, "B")));
    }

    #[test]
    fn applied_dominant_and_leading_tone_chords_of_one_target_are_one_dominant() {
        let (v_of_v, viio7_of_v) = (("D", Quality::Major), ("F#", Quality::DiminishedSeventh));
        assert!(is_dominant_and_leading_tone_chord(
            &label("C", Some("G"), v_of_v, "D"),
            &label("C", Some("G"), viio7_of_v, "F#")
        ));
    }

    #[test]
    fn chords_applied_to_different_targets_are_not_one_dominant() {
        let viio_of_v = ("F#", Quality::Diminished);
        assert!(!is_dominant_and_leading_tone_chord(
            &label("C", None, V, "G"),
            &label("C", Some("G"), viio_of_v, "F#")
        ));
    }

    #[test]
    fn a_dominant_and_a_leading_tone_chord_in_different_keys_are_not_one_dominant() {
        assert!(!is_dominant_and_leading_tone_chord(&label("C", None, V, "G"), &label("c", None, VIIO, "B")));
    }

    #[test]
    fn a_minor_triad_on_the_fifth_degree_is_not_a_dominant() {
        let v = ("G", Quality::Minor);
        assert!(!is_dominant_and_leading_tone_chord(&label("c", None, v, "G"), &label("c", None, VIIO, "B")));
    }

    #[test]
    fn the_subtonic_triad_is_not_a_leading_tone_chord() {
        let vii = ("B-", Quality::Major);
        assert!(!is_dominant_and_leading_tone_chord(&label("c", None, V, "G"), &label("c", None, vii, "B-")));
    }

    #[test]
    fn labels_that_differ_only_in_inversion_are_the_same_but_inversion() {
        assert!(is_same_but_inversion(&label("C", None, V, "G"), &label("C", None, V, "B")));
    }

    #[test]
    fn labels_on_different_roots_are_not_the_same_but_inversion() {
        assert!(!is_same_but_inversion(&label("C", None, V, "G"), &label("C", None, VIIO, "B")));
    }
}
