//! Readings offered beyond the offer margin, from round 38: where nothing else is offered within the margin
//! beside the first reading, the best-scoring reading of its chord in a key that one of the two readings tonicizes
//! where the other modulates to it is offered after it, whatever its score gap. Among the readings the search holds, the gap to the first barely tells acceptable
//! alternatives from unexplained ones, and for these readings not at all: they are acceptable about as often far
//! below the first as close to it (round 38).
//! Only what is offered changes: the search, the reading ranked first at the end and the reading at the time stay the same.

use super::probe_offers_relation::label_relation;
use crate::engine::model::KeyHypothesisId;
use crate::heard::Heard;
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

/// How near the moment, in quarter notes, the first reading's interpretation must hear the other key for a
/// reading of its chord in that key to be offered: the window within which the verdicts also count a change
/// of key placed at another chord as the same change. Round 55 measured wider windows (12 / 16 / 24 / 32 / 64
/// against 8: both experts' keys offered on tune +0.49 / +0.61 / +0.80 / +0.67 / +0.87 against +0.42), but the
/// readings they add beyond those of 8 have the expert's key right or written differently no more often than
/// unexplained, where those of 8 have it seven times as often.
const PIVOT_WINDOW: f64 = 8.0;

/// Reports whether an alternative reads the first reading's chord in another key that the first reading's own
/// interpretation holds within the window around the moment, before it or in the music heard since. The two then
/// hear one change of key placed at different chords, as a chord common to two keys can be heard in either
/// (Kostka, Payne and Almén 2023, pp. 302–303).
pub fn places_change_elsewhere(
    heard: &Heard,
    (first_holder, first): (KeyHypothesisId, &Label),
    alternative: &Label,
) -> bool {
    let (differs_in, _) = label_relation(alternative, first);
    if differs_in != "key" || alternative.key == first.key {
        return false;
    }
    let moment = heard.slices()[heard.now()].start;
    let is_near = |start: f64, end: f64| end > moment - PIVOT_WINDOW && start < moment + PIVOT_WINDOW;
    let segments = heard.segments_of(first_holder);
    let near = segments.iter().any(|segment| segment.label.key == alternative.key && is_near(segment.start, segment.end));
    near || is_key_before_unconfirmed_area(heard, first_holder, alternative)
}

/// Reports whether the alternative's key is the key held before the first reading's key area, where no cadence
/// has confirmed that area by the moment.
fn is_key_before_unconfirmed_area(heard: &Heard, first_holder: KeyHypothesisId, alternative: &Label) -> bool {
    let Some(segment) = heard.segment_covering(first_holder, heard.now()) else { return false };
    let Some(memory) = heard.remembered(&segment) else { return false };
    let key = segment.reading.function.key;
    if memory.held.key != key {
        return memory.held.key == alternative.key;
    }
    let slice = &heard.slices()[heard.now()];
    let confirmed = memory.held.confirmation(heard.slices(), slice, 3).is_some();
    !confirmed && memory.held.before == Some(alternative.key)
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
