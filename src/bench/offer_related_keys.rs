//! Forms, tried in round 38, of offering an alternative that reads the first reading's chord in a closely
//! related key whatever its score gap. Among the readings the search holds, the gap to the first barely tells
//! acceptable alternatives from unexplained ones, and for these readings not at all: they are acceptable about
//! as often far below the first as close to it (docs/design/ranked-low.md, round 38). The default is
//! `BestTonicizationBesideLoneFirst`.
//! Only what is offered changes: the search, the reading ranked first at the end and the reading at the time stay the same.

use super::probe_offers_relation::label_relation;
use crate::theory::label::Label;

/// Which alternatives in a closely related key are offered beyond the offer margin.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RelatedKeyOffers {
    Off,
    /// The first reading's chord, with its inversion, in a key that one reading tonicizes where the other
    /// modulates to it, in the relative key or in the parallel key. Kostka, Payne and Almén (2023, p. 298) hold
    /// that the line between tonicization and modulation "is not clearly defined", and that a move to the
    /// parallel key is a change of mode rather than a modulation; the relative key has the same signature, and
    /// minor-mode music has "a decided tendency to drift" toward its relative major (p. 105).
    Close,
    /// As `Close`, within a gap of 4.
    CloseWithinFour,
    /// As `Close`, for tonicization against modulation and the parallel key only.
    TonicizationOrParallel,
    /// As `Close`, each listed right after the first reading, ahead of the other alternatives:
    /// the first reading's chord heard in another key answers the question of its key, not of its chord.
    CloseAfterFirst,
    /// As `TonicizationOrParallel`, listed as `CloseAfterFirst` lists them.
    TonicizationOrParallelAfterFirst,
    /// As `CloseAfterFirst`, where they take only the places that the readings within the offer margin leave
    /// free, so that no reading offered within the margin is left out for them.
    CloseInFreePlaces,
    /// As `Close`, only where no other reading is offered within the offer margin beside the first, so that
    /// the readings it adds follow the first in the order of their scores and no reading is listed behind them.
    CloseBesideLoneFirst,
    /// As `CloseBesideLoneFirst`, adding only the best-scoring of them.
    BestCloseBesideLoneFirst,
    /// As `BestCloseBesideLoneFirst`, for tonicization against modulation only.
    BestTonicizationBesideLoneFirst,
}

impl RelatedKeyOffers {
    pub fn parse(value: &str) -> Result<RelatedKeyOffers, String> {
        match value {
            "0" => Ok(RelatedKeyOffers::Off),
            "1" => Ok(RelatedKeyOffers::Close),
            "2" => Ok(RelatedKeyOffers::CloseWithinFour),
            "3" => Ok(RelatedKeyOffers::TonicizationOrParallel),
            "4" => Ok(RelatedKeyOffers::CloseAfterFirst),
            "5" => Ok(RelatedKeyOffers::TonicizationOrParallelAfterFirst),
            "6" => Ok(RelatedKeyOffers::CloseInFreePlaces),
            "7" => Ok(RelatedKeyOffers::CloseBesideLoneFirst),
            "8" => Ok(RelatedKeyOffers::BestCloseBesideLoneFirst),
            "9" => Ok(RelatedKeyOffers::BestTonicizationBesideLoneFirst),
            _ => Err(format!("--related-key-offers takes 0 to 9, not {value}")),
        }
    }

    /// Reports whether an alternative with the given label and gap is offered beyond the offer margin,
    /// beside the first reading's label.
    pub fn admits(self, alternative: &Label, first: &Label, gap: f32) -> bool {
        let (differs_in, relation) = label_relation(alternative, first);
        let is_close = |relations: &[&str]| differs_in == "key" && relations.contains(&relation);
        const CLOSE: [&str; 3] = ["tonicization against modulation", "relative", "parallel"];
        match self {
            RelatedKeyOffers::Off => false,
            RelatedKeyOffers::Close
            | RelatedKeyOffers::CloseAfterFirst
            | RelatedKeyOffers::CloseInFreePlaces
            | RelatedKeyOffers::CloseBesideLoneFirst
            | RelatedKeyOffers::BestCloseBesideLoneFirst => is_close(&CLOSE),
            RelatedKeyOffers::CloseWithinFour => gap <= 4.0 && is_close(&CLOSE),
            RelatedKeyOffers::BestTonicizationBesideLoneFirst => is_close(&CLOSE[..1]),
            RelatedKeyOffers::TonicizationOrParallel | RelatedKeyOffers::TonicizationOrParallelAfterFirst => {
                is_close(&CLOSE[..1]) || is_close(&CLOSE[2..])
            }
        }
    }

    /// Reports whether the alternatives this form admits are listed right after the first reading.
    pub fn follows_first(self) -> bool {
        matches!(
            self,
            RelatedKeyOffers::CloseAfterFirst
                | RelatedKeyOffers::TonicizationOrParallelAfterFirst
                | RelatedKeyOffers::CloseInFreePlaces
        )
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
        assert!(RelatedKeyOffers::BestTonicizationBesideLoneFirst.admits(&alternative, &first, 3.0));
    }

    #[test]
    fn the_tonic_read_in_the_relative_minor_is_not_a_tonicization() {
        let (first, alternative) = (triad(("C", "major"), None, "C"), triad(("A", "minor"), None, "C"));
        assert!(!RelatedKeyOffers::BestTonicizationBesideLoneFirst.admits(&alternative, &first, 3.0));
    }

    #[test]
    fn the_tonic_read_in_the_relative_minor_is_a_close_key() {
        let (first, alternative) = (triad(("C", "major"), None, "C"), triad(("A", "minor"), None, "C"));
        assert!(RelatedKeyOffers::BestCloseBesideLoneFirst.admits(&alternative, &first, 3.0));
    }

    #[test]
    fn another_chord_in_a_close_key_is_not_admitted() {
        let (first, alternative) = (triad(("C", "major"), None, "C"), triad(("A", "minor"), None, "F"));
        assert!(!RelatedKeyOffers::Close.admits(&alternative, &first, 0.5));
    }
}
