//! Forms of a rule, tried in rounds 31 to 33, that leaves out of the readings offered
//! an alternative that does not fit the music heard by the time it is offered. The default, from round 33, is
//! `UnheardSeventhOnFirstChordInPlace`; under the checks of round 31's end, every form of round 31 worsens the key-alone
//! figures of the alternatives (see docs/design/offered-alternatives.md).
//! Only what is offered changes: the search, the reading ranked first at the end and the reading at the time stay the same.

use crate::engine::model::{ChordSegment, KeyHypothesisId};
use crate::heard::Heard;
use crate::pitch::pitch_class;
use crate::theory::label::Label;

/// Which alternatives are left out of the readings offered after the first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OfferFilter {
    Off,
    /// A seventh chord whose seventh its segment has not heard.
    /// Kostka, Payne and Almén (2023, p. 219) name a seventh chord where the seventh sounds,
    /// for all or part of the chord's duration.
    UnheardSeventh,
    /// A chord whose segment has not heard more of its root, third and seventh than the first reading's has not heard.
    /// The fifth is the member most often left out of a chord; a seventh chord cannot lose its root or seventh
    /// (Kostka, Payne and Almén 2023, pp. 82, 224, 237).
    UnheardMembers,
    /// A label that differs in key and in chord from every reading offered before it.
    KeyAndChord,
    /// Both `UnheardMembers` and `KeyAndChord`.
    MembersOrKeyAndChord,
    /// As `UnheardMembers`, counting the root and seventh alone, which a seventh chord cannot lose
    /// (Kostka, Payne and Almén 2023, pp. 224, 237).
    UnheardRootOrSeventh,
    /// `UnheardRootOrSeventh`, and also an alternative held across a change that the first reading hears:
    /// its segment covering the moment began before the first reading's did, its root differs from the
    /// first reading's, the first reading's segment has heard its own root, and the bass of the first
    /// reading's segment differs from that of the segment before it on the same reading.
    /// The change of harmony is heard where the bass arrives (Burstein and Straus 2016, p. 285).
    HeldAcrossArrival,
    /// As `UnheardSeventh`, but a reading left out keeps its place in the list, so that the reading after it
    /// does not take its place: the list offers fewer readings rather than others.
    UnheardSeventhInPlace,
    /// As `UnheardRootOrSeventh`, a reading left out keeping its place in the list.
    UnheardRootOrSeventhInPlace,
    /// As `UnheardSeventhInPlace`, only where the first reading names the same triad in the same key,
    /// so that the alternative adds nothing to it but a seventh not yet heard.
    UnheardSeventhOnFirstInPlace,
    /// As `UnheardSeventhOnFirstInPlace`, in any key and tonicization: the alternative's chord is the first
    /// reading's triad with a seventh added, which its segment has not heard, as V7/IV in E-flat beside I in E-flat
    /// before the D-flat sounds. A chord is heard as an applied dominant seventh only once its seventh sounds
    /// (Kostka, Payne and Almén 2023, p. 219: a seventh chord is named where the seventh sounds).
    UnheardSeventhOnFirstChordInPlace,
    /// As `UnheardSeventhInPlace`, only where the alternative's root is the first reading's (round 33, rejected:
    /// it leaves out seventh chords of another quality that were the only good reading offered).
    UnheardSeventhOnFirstRootInPlace,
    /// A chord that holds every pitch class of the first reading's chord, and members beside them that its
    /// segment has not heard, in any key, a reading left out keeping its place: `UnheardSeventhOnFirstChordInPlace`,
    /// and also, for instance, vi7 beside I before the sixth degree sounds.
    UnheardAddedMembersInPlace,
}

impl OfferFilter {
    pub fn parse(value: &str) -> Result<OfferFilter, String> {
        match value {
            "0" => Ok(OfferFilter::Off),
            "1" => Ok(OfferFilter::UnheardSeventh),
            "2" => Ok(OfferFilter::UnheardMembers),
            "3" => Ok(OfferFilter::KeyAndChord),
            "4" => Ok(OfferFilter::MembersOrKeyAndChord),
            "5" => Ok(OfferFilter::UnheardRootOrSeventh),
            "6" => Ok(OfferFilter::HeldAcrossArrival),
            "7" => Ok(OfferFilter::UnheardSeventhInPlace),
            "8" => Ok(OfferFilter::UnheardRootOrSeventhInPlace),
            "9" => Ok(OfferFilter::UnheardSeventhOnFirstInPlace),
            "10" => Ok(OfferFilter::UnheardSeventhOnFirstChordInPlace),
            "11" => Ok(OfferFilter::UnheardSeventhOnFirstRootInPlace),
            "12" => Ok(OfferFilter::UnheardAddedMembersInPlace),
            other => Err(format!("unknown --offer-filter {other}: use 0 to 12")),
        }
    }

    /// Reports whether a reading that the filter leaves out still takes up a place in the list.
    pub fn holds_place(self) -> bool {
        matches!(
            self,
            OfferFilter::UnheardSeventhInPlace
                | OfferFilter::UnheardRootOrSeventhInPlace
                | OfferFilter::UnheardSeventhOnFirstInPlace
                | OfferFilter::UnheardSeventhOnFirstChordInPlace
                | OfferFilter::UnheardSeventhOnFirstRootInPlace
                | OfferFilter::UnheardAddedMembersInPlace
        )
    }
}

/// The chord members, by index from the root, whose absence counts against an alternative:
/// the root, the third and the seventh.
const ESSENTIAL_MEMBERS: u8 = 0b1011;

/// The root and the seventh.
const ROOT_AND_SEVENTH: u8 = 0b1001;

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
    let Some(&(first, first_label)) = offered.first() else {
        return false;
    };
    let unheard = |hypothesis: KeyHypothesisId| {
        heard.segment_at(hypothesis, candidate.at).map_or(0, |s| unheard_members(&s.heard))
    };
    let lacks = |members: u8| {
        (unheard(candidate.hypothesis) & members).count_ones() > (unheard(first) & members).count_ones()
    };
    let differs_in_both =
        || offered.iter().all(|(_, label)| differs_in_key_and_chord(candidate.label, label));
    match filter {
        OfferFilter::Off => false,
        OfferFilter::UnheardSeventh | OfferFilter::UnheardSeventhInPlace => {
            unheard(candidate.hypothesis) & 0b1000 != 0
        }
        OfferFilter::UnheardMembers => lacks(ESSENTIAL_MEMBERS),
        OfferFilter::KeyAndChord => differs_in_both(),
        OfferFilter::MembersOrKeyAndChord => lacks(ESSENTIAL_MEMBERS) || differs_in_both(),
        OfferFilter::UnheardRootOrSeventh | OfferFilter::UnheardRootOrSeventhInPlace => {
            lacks(ROOT_AND_SEVENTH)
        }
        OfferFilter::UnheardSeventhOnFirstInPlace => {
            unheard(candidate.hypothesis) & 0b1000 != 0 && adds_seventh_to(&first_label, candidate.label)
        }
        OfferFilter::UnheardSeventhOnFirstChordInPlace => {
            unheard(candidate.hypothesis) & 0b1000 != 0
                && adds_seventh_to_chord(&first_label, candidate.label)
        }
        OfferFilter::UnheardSeventhOnFirstRootInPlace => {
            unheard(candidate.hypothesis) & 0b1000 != 0
                && pitch_class(first_label.root) == pitch_class(candidate.label.root)
        }
        OfferFilter::UnheardAddedMembersInPlace => heard
            .segment_at(candidate.hypothesis, candidate.at)
            .is_some_and(|s| adds_only_unheard_members(&first_label, &s.heard)),
        OfferFilter::HeldAcrossArrival => {
            lacks(ROOT_AND_SEVENTH) || is_held_across_arrival(heard, candidate, first)
        }
    }
}

/// Reports whether the candidate holds, from before it, a chord on another root across a change of chord
/// and of bass that the first reading hears, the first reading's new root having sounded.
pub fn is_held_across_arrival(heard: &Heard, candidate: &Candidate, first: KeyHypothesisId) -> bool {
    let segment = |hypothesis: KeyHypothesisId, at: usize| heard.segment_at(hypothesis, at).map(|s| s.heard);
    let (Some(held), Some(arrival)) =
        (segment(candidate.hypothesis, candidate.at), segment(first, candidate.at))
    else {
        return false;
    };
    let Some(before) = (arrival.start as usize).checked_sub(1).and_then(|at| segment(first, at)) else {
        return false;
    };
    held.start < arrival.start
        && pitch_class(held.chord.root) != pitch_class(arrival.chord.root)
        && arrival.has_heard_member(0)
        && pitch_class(arrival.bass_tpc()) != pitch_class(before.bass_tpc())
}

/// Returns the members of the segment's chord, one bit each from the root, that the segment has not heard.
fn unheard_members(segment: &ChordSegment) -> u8 {
    let members = segment.chord.members().count() as u32;
    !segment.members_heard & ((1u16 << members) - 1) as u8
}

/// Reports whether `alternative` is `first`'s triad, in the same key and on the same root, with a seventh added.
fn adds_seventh_to(first: &Label, alternative: &Label) -> bool {
    let pitch_classes =
        |label: &Label| label.chord().members().fold(0u16, |set, tpc| set | 1 << pitch_class(tpc));
    let (triad, seventh) = (pitch_classes(first), pitch_classes(alternative));
    let same_place = first.key == alternative.key && first.tonicized == alternative.tonicized;
    same_place
        && first.root == alternative.root
        && !first.quality.is_seventh()
        && alternative.quality.is_seventh()
        && triad & seventh == triad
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

/// Reports whether the segment's chord holds every pitch class of `first`'s chord and at least one member
/// beside them, and has heard none of the members beside them.
fn adds_only_unheard_members(first: &Label, segment: &ChordSegment) -> bool {
    let first_set = first.chord().members().fold(0u16, |set, tpc| set | 1 << pitch_class(tpc));
    let members: Vec<_> = segment.chord.members().collect();
    let set = members.iter().fold(0u16, |set, &tpc| set | 1 << pitch_class(tpc));
    let added: Vec<usize> =
        (0..members.len()).filter(|&i| first_set & 1 << pitch_class(members[i]) == 0).collect();
    set & first_set == first_set && !added.is_empty() && added.iter().all(|&i| !segment.has_heard_member(i))
}

fn differs_in_key_and_chord(a: &Label, b: &Label) -> bool {
    let same_key = a.key == b.key && a.tonicized == b.tonicized;
    let same_chord = a.chord() == b.chord() && a.inversion == b.inversion;
    !same_key && !same_chord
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
    fn the_filter_is_off_unless_asked_for() {
        assert_eq!(OfferFilter::parse("0"), Ok(OfferFilter::Off));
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
    fn the_same_chord_in_another_key_differs_in_key_alone() {
        assert!(!differs_in_key_and_chord(&label(0, 1, Quality::Major), &label(1, 1, Quality::Major)));
    }

    #[test]
    fn a_dominant_seventh_adds_a_seventh_to_the_major_triad_on_its_root() {
        assert!(adds_seventh_to(&label(0, 1, Quality::Major), &label(0, 1, Quality::DominantSeventh)));
    }

    #[test]
    fn a_seventh_chord_in_another_key_adds_nothing_to_the_first_reading() {
        assert!(!adds_seventh_to(&label(0, 1, Quality::Major), &label(1, 1, Quality::DominantSeventh)));
    }

    #[test]
    fn a_seventh_chord_on_another_triad_adds_nothing_to_the_first_reading() {
        assert!(!adds_seventh_to(&label(0, 1, Quality::Minor), &label(0, 1, Quality::DominantSeventh)));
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

    #[test]
    fn another_chord_in_another_key_differs_in_both() {
        assert!(differs_in_key_and_chord(&label(0, 1, Quality::Major), &label(1, 0, Quality::Major)));
    }
}
