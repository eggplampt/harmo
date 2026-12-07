//! The harmonic role of each chord of a reading in its own key, for the round 13 syntax probe.
//!
//! Roles follow Kostka, Payne and Almén's chart of diatonic progressions (2023, ch. 7):
//! iii leads to vi, vi to the pre-dominants ii and IV, these to the dominants V and viio, and those to I,
//! while I may go to any chord. A chord's level is its distance from the tonic on that chart.
//! An applied chord stands one level above the chord it tonicizes (ch. 15–16), so V/V is a pre-dominant.

use crate::theory::chord::Quality;
use crate::theory::key::{Degree, Mode};
use crate::theory::label::Label;
use serde::Serialize;

/// A chord's role in a phrase, read in the key of its label.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
pub enum Role {
    Tonic,
    /// A tonic six-four over the dominant that moves to a dominant: a dominant in function.
    CadentialSixFour,
    Dominant,
    PreDominant,
    Submediant,
    Mediant,
    /// An applied chord, with the degree of the chord it tonicizes.
    Applied(Degree),
    /// A chord outside the chart, such as bVII in major.
    Other,
}

impl Role {
    /// The chord's distance from the tonic on the chart of progressions, if it is on the chart.
    pub fn level(self) -> Option<u8> {
        match self {
            Role::Tonic => Some(0),
            Role::CadentialSixFour | Role::Dominant => Some(1),
            Role::PreDominant => Some(2),
            Role::Submediant => Some(3),
            Role::Mediant => Some(4),
            Role::Applied(target) => level_of_degree(target).map(|l| l + 1),
            Role::Other => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Role::Tonic => "T",
            Role::CadentialSixFour => "C64",
            Role::Dominant => "D",
            Role::PreDominant => "PD",
            Role::Submediant => "vi",
            Role::Mediant => "iii",
            Role::Applied(_) => "applied",
            Role::Other => "other",
        }
    }
}

/// Returns the role of a chord, given the chord that follows it in the same reading.
pub fn role_of(label: &Label, next: Option<&Label>) -> Role {
    match label.secondary {
        Some(target) if is_dominant_of(label) && target == DOMINANT => Role::PreDominant,
        Some(target) if is_dominant_of(label) => Role::Applied(target),
        Some(target) if label.degree == TONIC => role_of_degree(target),
        Some(_) => Role::Other,
        None if is_tonic_six_four(label) && next.is_some_and(|n| is_dominant(n) && n.key == label.key) => {
            Role::CadentialSixFour
        }
        None => diatonic_role(label),
    }
}

/// Reports whether moving from one chord to the next follows the chart, both read in one key.
/// Moves to or from a chord outside the chart return `None`.
pub fn is_syntactic(from: (&Label, Role), to: (&Label, Role)) -> Option<bool> {
    let (a, b) = (from.1.level()?, to.1.level()?);
    if to.0.secondary.is_some_and(|t| stands_on(from.0) == t.number) {
        return Some(true);
    }
    if let Role::Applied(target) = from.1 {
        return Some(resolves_to(target, to));
    }
    let is_deceptive = from.1 == Role::Dominant && to.1 == Role::Submediant;
    Some(a == 0 || b <= a || is_deceptive)
}

/// The degree of the key whose chord a label prolongs: its root's degree, or for an applied chord
/// such as V/V or I/V, its target's. A chord applied to the degree it follows prolongs it,
/// so moves between them are read in the target's key (Kostka, Payne and Almén 2023, ch. 15).
fn stands_on(label: &Label) -> u8 {
    label.secondary.map_or(label.degree.number, |t| t.number)
}

/// Whether an applied chord to `target` resolves on its target, on another chord applied to it,
/// or, for V, on a cadential six-four.
fn resolves_to(target: Degree, to: (&Label, Role)) -> bool {
    let (label, role) = to;
    let lands = label.secondary.is_none() && label.degree.number == target.number;
    let same_target = label.secondary.is_some_and(|t| t.number == target.number);
    lands || same_target || (target.number == 5 && role == Role::CadentialSixFour)
}

/// Reports whether the label is a dominant triad or seventh chord in root position.
pub fn is_root_dominant(label: &Label) -> bool {
    is_dominant(label) && label.degree.number == 5 && label.inversion == 0
}

/// Reports whether the label is a tonic triad in root position.
pub fn is_root_tonic(label: &Label) -> bool {
    label.secondary.is_none() && label.degree == TONIC && label.inversion == 0 && !label.quality.is_seventh()
}

/// Reports whether the label is a tonic triad over its fifth, not applied.
pub fn is_tonic_six_four(label: &Label) -> bool {
    label.secondary.is_none() && label.degree == TONIC && label.inversion == 2 && !label.quality.is_seventh()
}

const TONIC: Degree = Degree { number: 1, alteration: 0 };
const DOMINANT: Degree = Degree { number: 5, alteration: 0 };

/// The role of the diatonic chord on a degree, for a key-area label such as I/V.
fn role_of_degree(degree: Degree) -> Role {
    match level_of_degree(degree) {
        Some(0) => Role::Tonic,
        Some(1) => Role::Dominant,
        Some(2) => Role::PreDominant,
        Some(3) => Role::Submediant,
        Some(4) => Role::Mediant,
        _ => Role::Other,
    }
}

/// Reports whether the label is V or viio of its key, with or without a seventh, not applied.
fn is_dominant(label: &Label) -> bool {
    label.secondary.is_none() && is_dominant_of(label)
}

/// Reports whether the label is V or viio of the key it is read in.
fn is_dominant_of(label: &Label) -> bool {
    let mode = label.reference_key().mode;
    let is_leading_tone = label.degree == leading_tone(mode);
    let is_v = label.degree == DOMINANT;
    let v_quality = matches!(label.quality, Quality::Major | Quality::DominantSeventh);
    let vii_quality = matches!(
        label.quality,
        Quality::Diminished | Quality::DiminishedSeventh | Quality::HalfDiminishedSeventh
    );
    (is_v && v_quality) || (is_leading_tone && vii_quality)
}

fn leading_tone(mode: Mode) -> Degree {
    Degree { number: 7, alteration: if mode == Mode::Minor { 1 } else { 0 } }
}

fn diatonic_role(label: &Label) -> Role {
    if is_dominant(label) {
        return Role::Dominant;
    }
    if is_augmented_sixth(label.quality) {
        return Role::PreDominant;
    }
    let mode = label.key.mode;
    let Degree { number, alteration } = label.degree;
    match (number, alteration, mode) {
        (1, 0, _) => Role::Tonic,
        (2, 0 | -1, _) | (4, 0, _) => Role::PreDominant,
        (6, 0, _) | (6, -1, Mode::Major) => Role::Submediant,
        (3, 0, _) | (3, -1, Mode::Major) => Role::Mediant,
        (7, 0, Mode::Minor) => Role::Applied(Degree { number: 3, alteration: 0 }),
        _ => Role::Other,
    }
}

fn is_augmented_sixth(quality: Quality) -> bool {
    matches!(quality, Quality::ItalianSixth | Quality::FrenchSixth | Quality::GermanSixth)
}

fn level_of_degree(degree: Degree) -> Option<u8> {
    match degree.number {
        1 => Some(0),
        5 | 7 => Some(1),
        2 | 4 => Some(2),
        6 => Some(3),
        3 => Some(4),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::Chord;
    use crate::theory::key::Key;

    fn c_major(root: &str, quality: Quality, bass: &str) -> Label {
        let tpc = |n: &str| tpc_from_name(n).unwrap();
        Label::new(Key::parse("C", "major").unwrap(), None, Chord::new(tpc(root), quality), tpc(bass))
    }

    fn applied(root: &str, target: &str) -> Label {
        let tpc = |n: &str| tpc_from_name(n).unwrap();
        let (c, t) = (Key::parse("C", "major").unwrap(), Key::parse(target, "major").unwrap());
        Label::new(c, Some(t), Chord::new(tpc(root), Quality::DominantSeventh), tpc(root))
    }

    #[test]
    fn a_six_four_before_the_dominant_is_cadential() {
        let (six_four, v) = (c_major("C", Quality::Major, "G"), c_major("G", Quality::Major, "G"));
        assert_eq!(role_of(&six_four, Some(&v)), Role::CadentialSixFour);
    }

    #[test]
    fn the_dominant_of_the_dominant_is_a_pre_dominant() {
        assert_eq!(role_of(&applied("D", "G"), None), Role::PreDominant);
    }

    #[test]
    fn dominant_to_subdominant_is_a_retrogression() {
        let (v, iv) = (c_major("G", Quality::Major, "G"), c_major("F", Quality::Major, "F"));
        assert_eq!(is_syntactic((&v, Role::Dominant), (&iv, Role::PreDominant)), Some(false));
    }

    #[test]
    fn dominant_to_submediant_is_deceptive_and_syntactic() {
        let (v, vi) = (c_major("G", Quality::Major, "G"), c_major("A", Quality::Minor, "A"));
        assert_eq!(is_syntactic((&v, Role::Dominant), (&vi, Role::Submediant)), Some(true));
    }

    #[test]
    fn the_dominant_may_move_to_its_own_dominant() {
        let (v, v_of_v) = (c_major("G", Quality::Major, "G"), applied("D", "G"));
        assert_eq!(is_syntactic((&v, Role::Dominant), (&v_of_v, Role::PreDominant)), Some(true));
    }

    #[test]
    fn an_applied_chord_must_resolve_to_its_target() {
        let (v_of_ii, v) = (applied("A", "D"), c_major("G", Quality::Major, "G"));
        let target = Role::Applied(Degree { number: 2, alteration: 0 });
        assert_eq!(is_syntactic((&v_of_ii, target), (&v, Role::Dominant)), Some(false));
    }
}
