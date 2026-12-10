//! The role a chord plays in a phrase, for the oracle's `role` mode: tonic, pre-dominant or dominant,
//! following the harmonic functions of Kostka, Payne and Almén (2023) and Caplin (2024, Cadence).
//! The engine's own `Category` says how a chord is formed (diatonic, mixture, chromatic, applied),
//! not what it does, so it is not reused here.

use harmo::theory::chord::{Chord, Quality};
use harmo::theory::key::{Degree, Key};
use harmo::theory::label::Label;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Role {
    /// I, iii and vi in major; i, III and VI in minor.
    Tonic,
    /// ii, IV, the Neapolitan, augmented sixths, and chords applied to V.
    PreDominant,
    /// V, viio and their sevenths, and a tonic six-four over the dominant bass (a cadential six-four).
    Dominant,
    Other,
}

/// A chord's role, and for a chord applied to a degree other than V, the degree it is applied to:
/// V/ii is the dominant of ii, which is not the dominant of the key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ChordRole {
    pub role: Role,
    pub target: Option<Degree>,
}

/// Returns a label's role. Every tonic six-four counts as cadential.
pub fn label_role(label: &Label) -> ChordRole {
    chord_role(label.key, label.tonicized, label.chord(), label.inversion == 2)
}

/// Returns the role of a chord read in a key and perhaps tonicizing another,
/// given whether the chord's fifth is in the bass.
pub fn chord_role(key: Key, tonicized: Option<Key>, chord: Chord, fifth_in_bass: bool) -> ChordRole {
    let target = tonicized.map(|t| key.degree_of(t.tonic));
    let is_applied_to_dominant = target.is_some_and(|t| t == Degree { number: 5, alteration: 0 });
    if is_applied_to_dominant {
        return ChordRole { role: Role::PreDominant, target: None };
    }
    let reference = tonicized.unwrap_or(key);
    ChordRole { role: diatonic_role(reference, chord, fifth_in_bass), target }
}

fn diatonic_role(key: Key, chord: Chord, fifth_in_bass: bool) -> Role {
    use Quality::*;
    let number = key.degree_of(chord.root).number;
    match chord.quality {
        ItalianSixth | FrenchSixth | GermanSixth => Role::PreDominant,
        Other => Role::Other,
        Major | Minor if number == 1 && fifth_in_bass => Role::Dominant,
        _ => match number {
            1 | 3 | 6 => Role::Tonic,
            2 | 4 => Role::PreDominant,
            5 => Role::Dominant,
            7 if matches!(chord.quality, Diminished | DiminishedSeventh | HalfDiminishedSeventh) => {
                Role::Dominant
            }
            _ => Role::Other,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use harmo::pitch::tpc_from_name;

    fn key(name: &str) -> Key {
        Key::parse(name, "major").unwrap()
    }

    fn role_in_c(root: &str, quality: Quality, fifth_in_bass: bool) -> Role {
        chord_role(key("C"), None, Chord::new(tpc_from_name(root).unwrap(), quality), fifth_in_bass).role
    }

    #[test]
    fn submediant_is_tonic() {
        assert_eq!(role_in_c("A", Quality::Minor, false), Role::Tonic);
    }

    #[test]
    fn supertonic_seventh_is_pre_dominant() {
        assert_eq!(role_in_c("D", Quality::MinorSeventh, false), Role::PreDominant);
    }

    #[test]
    fn leading_tone_seventh_is_dominant() {
        assert_eq!(role_in_c("B", Quality::HalfDiminishedSeventh, false), Role::Dominant);
    }

    #[test]
    fn tonic_six_four_is_dominant() {
        assert_eq!(role_in_c("C", Quality::Major, true), Role::Dominant);
    }

    #[test]
    fn applied_dominant_of_dominant_is_pre_dominant() {
        let chord = Chord::new(tpc_from_name("D").unwrap(), Quality::DominantSeventh);
        assert_eq!(chord_role(key("C"), Some(key("G")), chord, false).role, Role::PreDominant);
    }

    #[test]
    fn applied_dominant_of_subdominant_names_its_target() {
        let chord = Chord::new(tpc_from_name("C").unwrap(), Quality::DominantSeventh);
        let role = chord_role(key("C"), Some(key("F")), chord, false);
        assert_eq!(role.target, Some(Degree { number: 4, alteration: 0 }));
    }
}
