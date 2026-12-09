//! Readings offered beyond the offer margin, from round 38: where nothing else is offered within the margin
//! beside the first reading, the best-scoring reading of its chord in a key that one of the two readings tonicizes
//! where the other modulates to it is offered after it, whatever its score gap. Among the readings the search holds, the gap to the first barely tells acceptable
//! alternatives from unexplained ones, and for these readings not at all: they are acceptable about as often far
//! below the first as close to it (round 38).
//! Only what is offered changes: the search, the reading ranked first at the end and the reading at the time stay the same.

use super::probe_offers_relation::label_relation;
use crate::theory::label::Label;

/// Whether readings in a related key are offered beyond the offer margin.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RelatedKeyOffers {
    Off,
    /// The first reading's chord, with its inversion, in a key that one of the two readings tonicizes where the
    /// other modulates to it. Kostka, Payne and Almén (2023, p. 298) hold that the line between tonicization and
    /// modulation "is not clearly defined".
    Tonicization,
}

impl RelatedKeyOffers {
    /// Reports whether an alternative with the given label may be offered beyond the offer margin beside the
    /// first reading's label.
    pub fn admits(self, alternative: &Label, first: &Label) -> bool {
        let (differs_in, relation) = label_relation(alternative, first);
        self == RelatedKeyOffers::Tonicization
            && differs_in == "key"
            && relation == "tonicization against modulation"
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::Key;

    /// The major triad on `root` in root position, in `key` of `mode`, tonicizing `tonicized` if given.
    fn triad(key: (&str, &str), tonicized: Option<&str>, root: &str) -> Label {
        let key = Key::parse(key.0, key.1).unwrap();
        let tonicized = tonicized.map(|tonic| Key::parse(tonic, "major").unwrap());
        let root = tpc_from_name(root).unwrap();
        Label::new(key, tonicized, Chord::new(root, Quality::Major), root)
    }

    #[test]
    fn a_dominant_in_the_key_the_first_reading_tonicizes_is_admitted() {
        let (first, alternative) = (triad(("C", "major"), Some("F"), "C"), triad(("F", "major"), None, "C"));
        assert!(RelatedKeyOffers::Tonicization.admits(&alternative, &first));
    }

    #[test]
    fn the_tonic_read_in_the_relative_minor_is_not_a_tonicization() {
        let (first, alternative) = (triad(("C", "major"), None, "C"), triad(("A", "minor"), None, "C"));
        assert!(!RelatedKeyOffers::Tonicization.admits(&alternative, &first));
    }
}
