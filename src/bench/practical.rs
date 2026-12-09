//! The practical verdict: whether a reading's label at a frame is right, right but written differently,
//! a defensible alternative, or unexplained, as docs/design/practical-measures.md proposes.
//! An unexplained label is not known to be wrong: the category is a ceiling on what is wrong.
//!
//! Every verdict is decided by the experts' labels, the notes of the score and cited rules of labelling.
//! The engine's scores and margins take no part. The verdict is for reports only: no rule uses it.

use super::equivalence::{Credit, ExpertView};
use super::equivalence_detail::JudgedReading;
use super::frames::LabelRuns;
use super::practical_chord::{ChordPlace, ChordVerdict, chord_verdict};
use super::practical_key::{KeyVerdict, key_verdict};
use serde::Serialize;

/// The four categories of the headline, best first.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize)]
pub enum Category {
    /// An expert of the piece gives exactly this label.
    Right,
    /// The label names what an expert's label names, written another way.
    Rewritten,
    /// The label differs from every expert's in a way that the sources leave open.
    Defensible,
    /// None of the above: a difference that no rule accounts for.
    Unexplained,
}

pub const CATEGORIES: [Category; 4] =
    [Category::Right, Category::Rewritten, Category::Defensible, Category::Unexplained];

impl Category {
    pub fn name(self) -> &'static str {
        match self {
            Category::Right => "right",
            Category::Rewritten => "written differently",
            Category::Defensible => "defensible",
            Category::Unexplained => "unexplained",
        }
    }
}

/// How a verdict was reached, in the order of the report's rows.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug, Serialize)]
pub enum Kind {
    /// The main expert's label.
    Exact,
    /// Another expert's label, where the main expert's differs.
    SecondExpert,
    /// An equivalent of the main expert's label under full eq.
    Equivalent,
    /// An equivalent of another expert's label under full eq, and of the main expert's in no way.
    EquivalentSecond,
    /// The expert's chord in the expert's key with another numeral, such as II against V/V.
    SameChord,
    /// The expert's chord in a key that the expert holds nearby: a change of key placed elsewhere.
    KeyPlacement,
    /// The expert's chord in a key that one reading tonicizes nearby where the other modulates.
    KeyTonicization,
    /// The expert's chord in the other mode of the expert's tonic.
    KeyParallel,
    /// The expert's chord in the relative key of the expert's, or in the same key spelled another way.
    KeyRelated,
    /// The expert's chord over another bass, which is the lowest note sounding.
    ChordBass,
    /// The expert's chord with or without its seventh, as the notes allow.
    ChordSeventh,
    /// The dominant against the leading-tone chord of the same tonic.
    ChordDominant,
    /// Another chord that fits the notes sounding at least as well as the expert's.
    ChordFit,
    /// An alternative offered after the first reading that names the expert's chord in the expert's key
    /// with another numeral, such as V/iv against I. A different numeral names a different function,
    /// and judges called most such alternatives defensible or wrong rather than written differently.
    AlternativeNumeral,
    /// The key and the chord both differ, each in one of the defensible ways above.
    /// The refinement in use counts such a label as unexplained, so no frame has this kind.
    KeyAndChord,
    /// The key differs in none of the defensible ways; the chord is the expert's or defensible.
    UnexplainedKey,
    /// The chord differs in none of the defensible ways; the key is the expert's or defensible.
    UnexplainedChord,
    /// The key and the chord both differ.
    UnexplainedKeyAndChord,
    /// The reading gives no label where the expert gives one.
    Unread,
}

pub const KINDS: [Kind; 19] = [
    Kind::Exact,
    Kind::SecondExpert,
    Kind::Equivalent,
    Kind::EquivalentSecond,
    Kind::SameChord,
    Kind::KeyPlacement,
    Kind::KeyTonicization,
    Kind::KeyParallel,
    Kind::KeyRelated,
    Kind::ChordBass,
    Kind::ChordSeventh,
    Kind::ChordDominant,
    Kind::ChordFit,
    Kind::AlternativeNumeral,
    Kind::KeyAndChord,
    Kind::UnexplainedKey,
    Kind::UnexplainedChord,
    Kind::UnexplainedKeyAndChord,
    Kind::Unread,
];

impl Kind {
    pub fn category(self) -> Category {
        match self {
            Kind::Exact | Kind::SecondExpert => Category::Right,
            Kind::Equivalent | Kind::EquivalentSecond | Kind::SameChord => Category::Rewritten,
            Kind::UnexplainedKey | Kind::UnexplainedChord | Kind::UnexplainedKeyAndChord | Kind::Unread => {
                Category::Unexplained
            }
            _ => Category::Defensible,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::Exact => "the main expert's label",
            Kind::SecondExpert => "another expert's label",
            Kind::Equivalent => "an equivalent of the main expert's label",
            Kind::EquivalentSecond => "an equivalent of another expert's label",
            Kind::SameChord => "same key and chord, another numeral",
            Kind::KeyPlacement => "key: a change of key placed elsewhere",
            Kind::KeyTonicization => "key: tonicization against modulation",
            Kind::KeyParallel => "key: the other mode of the same tonic",
            Kind::KeyRelated => "key: the relative key, or the same key spelled another way",
            Kind::ChordBass => "chord: the lowest note sounding as the bass",
            Kind::ChordSeventh => "chord: with or without the seventh",
            Kind::ChordDominant => "chord: V against vii",
            Kind::ChordFit => "chord: another chord that fits the notes as well",
            Kind::AlternativeNumeral => "alternative: same key and chord, another numeral",
            Kind::KeyAndChord => "key and chord, each defensible",
            Kind::UnexplainedKey => "key",
            Kind::UnexplainedChord => "chord",
            Kind::UnexplainedKeyAndChord => "key and chord",
            Kind::Unread => "no label",
        }
    }

    pub fn index(self) -> usize {
        self as usize
    }

    /// Returns the kind to report when the verdict comes from an expert other than the main one.
    pub fn from_another_expert(self) -> Kind {
        match self {
            Kind::Exact => Kind::SecondExpert,
            Kind::Equivalent => Kind::EquivalentSecond,
            kind => kind,
        }
    }
}

/// A reading with the runs of its equal labels.
pub struct ReadingRuns<'a> {
    pub reading: &'a JudgedReading<'a>,
    pub runs: &'a LabelRuns,
}

/// An expert's analysis with the runs of its equal labels.
pub struct ExpertRuns<'a> {
    pub view: &'a ExpertView<'a>,
    pub runs: &'a LabelRuns,
}

/// The refinements of the rules that a judged sample tried, each of which can be left out,
/// so that the sample can be drawn again. docs/design/practical-measures.md records the trial.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Refinements {
    /// A label whose key and chord both differ defensibly is unexplained.
    pub joint_unexplained: bool,
    /// The relative key and a respelling of the key are defensible where the chord is the expert's.
    pub related_keys: bool,
    /// Another chord that fits the notes of the span must fit those of the frame itself as well.
    pub fit_at_frame: bool,
}

impl Refinements {
    pub const NONE: Refinements =
        Refinements { joint_unexplained: false, related_keys: false, fit_at_frame: false };
    /// The refinements in use: the judged sample kept all three.
    pub const ADOPTED: Refinements =
        Refinements { joint_unexplained: true, related_keys: true, fit_at_frame: true };
    /// The refinements tried, each alone, with the name of the group of frames that each moves.
    pub const TRIED: [(&'static str, Refinements); 3] = [
        (
            "trial: key and chord, each defensible",
            Refinements { joint_unexplained: true, ..Refinements::NONE },
        ),
        ("trial: relative or respelled key", Refinements { related_keys: true, ..Refinements::NONE }),
        (
            "trial: chord that does not fit at the moment",
            Refinements { fit_at_frame: true, ..Refinements::NONE },
        ),
    ];
}

/// Returns how the reading's label at the frame stands against the expert's,
/// or `None` where the expert gives no label.
/// Where the expert's view judges alternatives, the expert's chord in the expert's key under another numeral
/// is defensible rather than written differently.
pub fn kind_against(
    expert: &ExpertRuns,
    judged: &ReadingRuns,
    place: &ChordPlace,
    refinements: Refinements,
) -> Option<Kind> {
    let frame = place.frame;
    let truth = expert.view.labels.get(frame).copied().flatten()?;
    let Some(label) = judged.reading.labels[frame] else {
        return Some(Kind::Unread);
    };
    Some(match expert.view.credit_in(judged.reading, frame) {
        Some(Credit::Exact) => Kind::Exact,
        Some(_) => Kind::Equivalent,
        None => {
            let key = key_verdict(expert.view, judged.reading, frame, refinements.related_keys);
            let spans = [judged.runs.span_at(frame), expert.runs.span_at(frame)];
            let kind =
                combine(key, chord_verdict(&truth, &label, place, spans), refinements.joint_unexplained);
            as_alternative(kind, expert.view.judging.alternative)
        }
    })
}

/// Returns the kind of a verdict on an alternative where `alternative` holds, and the kind unchanged otherwise:
/// the expert's chord in the expert's key under another numeral is then defensible.
pub fn as_alternative(kind: Kind, alternative: bool) -> Kind {
    if alternative && kind == Kind::SameChord { Kind::AlternativeNumeral } else { kind }
}

/// Joins the verdicts on the key and on the chord of a label that full eq does not credit.
/// A relative or respelled key is defensible only with the expert's chord.
/// With `joint_unexplained`, a defensible key and a defensible chord together are unexplained.
pub fn combine(key: KeyVerdict, chord: ChordVerdict, joint_unexplained: bool) -> Kind {
    match (key, chord) {
        (KeyVerdict::Unexplained, ChordVerdict::Unexplained) => Kind::UnexplainedKeyAndChord,
        (KeyVerdict::Relative | KeyVerdict::Enharmonic, ChordVerdict::Same) => Kind::KeyRelated,
        (KeyVerdict::Unexplained | KeyVerdict::Relative | KeyVerdict::Enharmonic, _) => Kind::UnexplainedKey,
        (_, ChordVerdict::Unexplained) => Kind::UnexplainedChord,
        (KeyVerdict::Same, ChordVerdict::Same) => Kind::SameChord,
        (KeyVerdict::Placement, ChordVerdict::Same) => Kind::KeyPlacement,
        (KeyVerdict::Tonicization, ChordVerdict::Same) => Kind::KeyTonicization,
        (KeyVerdict::Parallel, ChordVerdict::Same) => Kind::KeyParallel,
        (KeyVerdict::Same, ChordVerdict::Bass) => Kind::ChordBass,
        (KeyVerdict::Same, ChordVerdict::Seventh) => Kind::ChordSeventh,
        (KeyVerdict::Same, ChordVerdict::Dominant) => Kind::ChordDominant,
        (KeyVerdict::Same, ChordVerdict::Fit) => Kind::ChordFit,
        _ if joint_unexplained => Kind::UnexplainedKeyAndChord,
        _ => Kind::KeyAndChord,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_are_listed_in_the_order_of_their_indices() {
        assert!(KINDS.iter().enumerate().all(|(index, kind)| kind.index() == index));
    }

    #[test]
    fn kinds_are_listed_by_category() {
        assert!(KINDS.windows(2).all(|pair| pair[0].category() <= pair[1].category()));
    }

    #[test]
    fn an_unexplained_key_leaves_the_frame_unexplained_whatever_the_chord() {
        assert_eq!(combine(KeyVerdict::Unexplained, ChordVerdict::Same, false), Kind::UnexplainedKey);
    }

    #[test]
    fn a_defensible_key_with_an_unexplained_chord_is_unexplained() {
        assert_eq!(combine(KeyVerdict::Placement, ChordVerdict::Unexplained, false), Kind::UnexplainedChord);
    }

    #[test]
    fn a_defensible_key_and_a_defensible_chord_are_unexplained_together() {
        assert_eq!(combine(KeyVerdict::Parallel, ChordVerdict::Bass, true).category(), Category::Unexplained);
    }

    #[test]
    fn a_defensible_key_and_a_defensible_chord_were_defensible_together_before_the_refinement() {
        assert_eq!(combine(KeyVerdict::Parallel, ChordVerdict::Bass, false), Kind::KeyAndChord);
    }

    #[test]
    fn the_relative_key_with_the_experts_chord_is_defensible() {
        assert_eq!(combine(KeyVerdict::Relative, ChordVerdict::Same, true), Kind::KeyRelated);
    }

    #[test]
    fn the_relative_key_with_another_chord_is_unexplained() {
        assert_eq!(combine(KeyVerdict::Relative, ChordVerdict::Bass, true), Kind::UnexplainedKey);
    }

    #[test]
    fn the_same_key_and_chord_under_another_numeral_is_written_differently() {
        assert_eq!(combine(KeyVerdict::Same, ChordVerdict::Same, false).category(), Category::Rewritten);
    }

    #[test]
    fn an_alternative_in_the_same_key_and_chord_under_another_numeral_is_defensible() {
        let kind = combine(KeyVerdict::Same, ChordVerdict::Same, true);
        assert_eq!(as_alternative(kind, true).category(), Category::Defensible);
    }

    #[test]
    fn the_first_reading_in_the_same_key_and_chord_under_another_numeral_stays_written_differently() {
        let kind = combine(KeyVerdict::Same, ChordVerdict::Same, true);
        assert_eq!(as_alternative(kind, false).category(), Category::Rewritten);
    }

    #[test]
    fn another_experts_exact_label_is_right() {
        assert_eq!(Kind::Exact.from_another_expert().category(), Category::Right);
    }
}
