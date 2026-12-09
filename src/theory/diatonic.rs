//! The chords that belong to a key: one definition shared by the rules about changes of key, the pivot
//! chords, the notes that the explanations call foreign to a key, and the diatonic entries of the
//! vocabulary of readings.
//!
//! A chord belongs to a key when every note of it lies in the key's scale: the major scale or,
//! in minor, the natural minor scale with the sixth and seventh degrees either lowered or raised,
//! as in the descending and ascending melodic minor scales.
//! In minor, scale degrees 6 and 7 are variable (Kostka, Payne and Almén 2023, p. 65), and a pivot chord
//! may use any note of either melodic minor scale (Burstein and Straus 2016, p. 384).

use super::chord::{Chord, Quality};
use super::key::Key;

/// Reports whether every note of the chord belongs to the key's scale:
/// the major scale, or in minor the ascending or descending melodic minor scale,
/// so that III, minor v, IV and the subtonic VII are diatonic in minor.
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
    fn a_chord_of_the_melodic_minor_scale_is_diatonic_in_minor() {
        assert!(is_diatonic(chord("D", Quality::Major), key("A", "minor")));
    }

    #[test]
    fn the_subdominant_seventh_with_the_raised_sixth_is_diatonic_in_minor() {
        assert!(is_diatonic(chord("E", Quality::DominantSeventh), key("B", "minor")));
    }

    #[test]
    fn the_major_tonic_is_not_diatonic_in_minor() {
        assert!(!is_diatonic(chord("A", Quality::Major), key("A", "minor")));
    }

    #[test]
    fn the_lowered_sixth_is_not_diatonic_in_major() {
        assert!(!is_diatonic(chord("F", Quality::Minor), key("C", "major")));
    }
}
