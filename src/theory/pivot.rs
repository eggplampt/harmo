//! Pivot chords: the chords common to two keys, through which a modulation can pass
//! as a chord of both (Kostka, Payne and Almén 2023, pp. 302–304; Burstein and Straus 2016, pp. 371–372).

use super::chord::{Chord, Quality};
use super::key::Key;

/// Reports whether the chord can serve as a pivot in a modulation between the two keys:
/// the keys have different tonics and the chord is diatonic to both.
/// A change of mode keeps the tonic, so it is not a modulation (Kostka, Payne and Almén 2023, p. 298),
/// and Burstein and Straus require a pivot chord to be "diatonic in both keys" (2016, p. 371).
/// Altered chords, which can also serve (Kostka, Payne and Almén 2023, pp. 313–314, 370), are left out.
pub fn can_pivot(chord: Chord, from: Key, to: Key) -> bool {
    from.tonic != to.tonic && is_diatonic(chord, from) && is_diatonic(chord, to)
}

/// Reports whether every note of the chord belongs to the key's scale:
/// the major scale, or in minor the ascending or descending melodic minor scale,
/// so that III, minor v, IV and the subtonic VII are diatonic in minor (Burstein and Straus 2016, p. 384).
pub fn is_diatonic(chord: Chord, key: Key) -> bool {
    chord.quality != Quality::Other && chord.members().all(|member| key.is_scale_tone(member))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::tpc_from_name;

    fn chord(root: &str, quality: Quality) -> Chord {
        Chord::new(tpc_from_name(root).unwrap(), quality)
    }

    fn key(tonic: &str, mode: &str) -> Key {
        Key::parse(tonic, mode).unwrap()
    }

    #[test]
    fn the_tonic_of_the_first_key_is_a_pivot_to_its_dominant() {
        assert!(can_pivot(chord("C", Quality::Major), key("C", "major"), key("G", "major")));
    }

    #[test]
    fn a_chord_with_the_new_keys_leading_tone_is_not_a_pivot() {
        assert!(!can_pivot(chord("D", Quality::Major), key("C", "major"), key("G", "major")));
    }

    #[test]
    fn the_supertonic_of_b_flat_is_a_pivot_to_c_minor() {
        assert!(can_pivot(chord("C", Quality::Minor), key("B-", "major"), key("C", "minor")));
    }

    #[test]
    fn a_chord_of_the_melodic_minor_scale_is_diatonic_in_minor() {
        assert!(is_diatonic(chord("D", Quality::Major), key("A", "minor")));
    }

    #[test]
    fn a_chord_is_no_pivot_between_a_key_and_itself() {
        assert!(!can_pivot(chord("C", Quality::Major), key("C", "major"), key("C", "major")));
    }

    #[test]
    fn the_dominant_is_no_pivot_between_parallel_keys() {
        assert!(!can_pivot(chord("G", Quality::Major), key("C", "minor"), key("C", "major")));
    }

    #[test]
    fn a_seventh_chord_needs_its_seventh_in_both_keys() {
        assert!(!can_pivot(chord("C", Quality::MajorSeventh), key("C", "major"), key("F", "major")));
    }
}
