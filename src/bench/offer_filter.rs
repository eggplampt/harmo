//! The rule, from round 33, that leaves out of the readings offered an alternative that does not fit the
//! music heard by the time it is offered: an alternative whose chord is the first reading's triad with a
//! seventh added, while its segment has not heard that seventh. Other forms were tried in rounds 31 to 33 and rejected.
//! Only what is offered changes: the search, the reading ranked first at the end and the reading at the time stay the same.

use crate::engine::model::{ChordSegment, KeyHypothesisId};
use crate::heard::Heard;
use crate::pitch::pitch_class;
use crate::theory::label::Label;

/// Whether alternatives are left out of the readings offered after the first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OfferFilter {
    Off,
    /// An alternative whose chord is the first reading's triad with a seventh added, in any key and tonicization,
    /// while its segment has not heard that seventh, as V7/IV in E-flat beside I in E-flat before the D-flat sounds.
    /// A chord is heard as an applied dominant seventh only once its seventh sounds
    /// (Kostka, Payne and Almén 2023, p. 219: a seventh chord is named where the seventh sounds).
    /// A reading left out keeps its place in the list, so that the reading after it does not take its place:
    /// the list offers fewer readings rather than others.
    UnheardSeventhOnFirstChordInPlace,
}

/// An alternative that may be offered after the readings already chosen at slice `at`.
pub struct Candidate<'a> {
    pub hypothesis: KeyHypothesisId,
    pub label: &'a Label,
    pub at: usize,
}

/// Where the offer filter leaves a reading out of the joint list.
pub const FILTER_CODE: &str = concat!(file!(), ":", line!());

/// Reports whether the filter leaves the candidate out, given the readings already offered, the first first.
pub fn is_left_out(
    heard: &Heard,
    filter: OfferFilter,
    candidate: &Candidate,
    offered: &[(KeyHypothesisId, Label)],
) -> bool {
    let Some((_, first_label)) = offered.first() else {
        return false;
    };
    match filter {
        OfferFilter::Off => false,
        OfferFilter::UnheardSeventhOnFirstChordInPlace => {
            let unheard =
                heard.segment_at(candidate.hypothesis, candidate.at).map_or(0, |s| unheard_members(&s.heard));
            unheard & 0b1000 != 0 && adds_seventh_to_chord(first_label, candidate.label)
        }
    }
}

/// Returns the members of the segment's chord, one bit each from the root, that the segment has not heard.
fn unheard_members(segment: &ChordSegment) -> u8 {
    let members = segment.chord.members().count() as u32;
    !segment.members_heard & ((1u16 << members) - 1) as u8
}

/// Reports whether `alternative`'s chord is `first`'s triad, on the same root, with a seventh added,
/// in whatever key and tonicization.
fn adds_seventh_to_chord(first: &Label, alternative: &Label) -> bool {
    let pitch_classes =
        |label: &Label| label.chord().members().fold(0u16, |set, tpc| set | 1 << pitch_class(tpc));
    let (triad, seventh) = (pitch_classes(first), pitch_classes(alternative));
    pitch_class(first.root) == pitch_class(alternative.root)
        && !first.quality.is_seventh()
        && alternative.quality.is_seventh()
        && triad & seventh == triad
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::{Key, Mode};

    fn label(tonic: i32, root: i32, quality: Quality) -> Label {
        Label::new(Key::new(tonic, Mode::Major), None, Chord::new(root, quality), root)
    }

    #[test]
    fn a_seventh_chord_that_has_heard_only_its_triad_lacks_its_seventh() {
        let segment = ChordSegment {
            members_heard: 0b0111,
            ..crate::engine::test_layers::chord_segment(Chord::new(1, Quality::DominantSeventh))
        };
        assert_eq!(unheard_members(&segment), 0b1000);
    }

    #[test]
    fn a_dominant_seventh_in_another_key_adds_a_seventh_to_the_first_readings_triad() {
        // V7/IV in E-flat (or V7 in A-flat) beside I in E-flat: the same triad with a seventh added.
        let applied =
            Label::new(Key::new(-4, Mode::Major), None, Chord::new(-3, Quality::DominantSeventh), -3);
        assert!(adds_seventh_to_chord(&label(-3, -3, Quality::Major), &applied));
    }

    #[test]
    fn a_seventh_chord_on_another_triad_adds_nothing_to_the_first_readings_chord() {
        assert!(!adds_seventh_to_chord(&label(0, 1, Quality::Minor), &label(1, 1, Quality::DominantSeventh)));
    }
}
