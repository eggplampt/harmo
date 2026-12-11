//! The questions about a cadence that the sources leave open and the bench can test from the labels: a cadence
//! offered that answers one of them otherwise than a label at its arrival is defensible, not unexplained.

use super::cadence_labels::CadenceLabel;
use crate::cadence::{Cadence, CadenceKind};
use crate::theory::key::{Key, Mode};

/// Reports whether the offered cadence and the label hear one arrival as the two sides of a reinterpreted half
/// cadence: an authentic cadence in the key of the dominant of a major key, after which the music returns at once to
/// that key, is heard both as a perfect cadence in the new key and as a half cadence in the old, both "entirely
/// operative in our listening experience" (Caplin 2024, pp. 121–122). The label's key and the key of the analyst's
/// next label decide where the music goes; the offered cadence must name the other side.
pub fn is_reinterpreted_half(offered: &Cadence, label: &CadenceLabel) -> bool {
    let (Some(kind), Some(key), Some(home)) = (label.kind, label.key, label.key_after) else {
        return false;
    };
    if home.mode != Mode::Major {
        return false;
    }
    let dominant = Key::new(home.tonic + 1, Mode::Major);
    let is_authentic = |kind: CadenceKind| matches!(kind, CadenceKind::Pac | CadenceKind::Iac);
    let label_authentic = is_authentic(kind) && key == dominant;
    let label_half = kind == CadenceKind::Half && key == home;
    let offered_authentic = is_authentic(offered.kind) && offered.key == dominant;
    let offered_half = offered.kind == CadenceKind::Half && offered.key == home;
    (label_authentic && offered_half) || (label_half && offered_authentic)
}

#[cfg(test)]
mod tests {
    use super::*;

    const C: Key = Key { tonic: 0, mode: Mode::Major };
    const G: Key = Key { tonic: 1, mode: Mode::Major };

    fn label(kind: CadenceKind, key: Key, key_after: Key) -> CadenceLabel {
        CadenceLabel { time: 4.0, kind: Some(kind), key: Some(key), key_after: Some(key_after) }
    }

    fn offered(kind: CadenceKind, key: Key) -> Cadence {
        Cadence { slice: 1, kind, key }
    }

    #[test]
    fn a_half_cadence_in_the_home_key_answers_a_perfect_cadence_in_its_dominant_followed_by_the_home_key() {
        let pac_in_g = label(CadenceKind::Pac, G, C);
        assert!(is_reinterpreted_half(&offered(CadenceKind::Half, C), &pac_in_g));
    }

    #[test]
    fn a_perfect_cadence_in_the_dominant_answers_a_half_cadence_of_the_home_key() {
        let half_in_c = label(CadenceKind::Half, C, C);
        assert!(is_reinterpreted_half(&offered(CadenceKind::Iac, G), &half_in_c));
    }

    #[test]
    fn a_cadence_in_the_dominant_that_the_music_stays_after_is_not_reinterpreted() {
        let pac_in_g = label(CadenceKind::Pac, G, G);
        assert!(!is_reinterpreted_half(&offered(CadenceKind::Half, C), &pac_in_g));
    }

    #[test]
    fn a_minor_home_key_has_no_reinterpreted_half_cadence() {
        let a_minor = Key { tonic: 3, mode: Mode::Minor };
        let pac_in_e = label(CadenceKind::Pac, Key { tonic: 4, mode: Mode::Major }, a_minor);
        assert!(!is_reinterpreted_half(&offered(CadenceKind::Half, a_minor), &pac_in_e));
    }
}
