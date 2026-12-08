//! The trace of a key change: the `modulation.*` rules that found its pivot chord, each with what it found.

use super::rules::{CHANGE_OF_MODE, NO_COMMON_CHORD, PIVOT_CHORD, POINT_OF_MODULATION};
use super::{KeyChange, Passage};
use crate::cadence::trace::Finding;
use crate::pitch::tpc_name;
use crate::theory::key::Key;
use crate::theory::label::Label;
use crate::theory::pivot::can_pivot;

/// Returns the Roman numeral of a label's chord in a key, in the label's inversion.
/// In the label's own key it is the numeral the label gives, which may be that of an applied chord,
/// so that it agrees with the reading. In another key it is the numeral of the chord's root there.
pub fn figure_in(label: &Label, key: Key) -> String {
    if label.key == key {
        return label.figure();
    }
    Label::new(key, None, label.chord(), label.bass()).figure()
}

/// Names a label's chord by root and quality, such as "CM".
pub fn chord_name(label: &Label) -> String {
    format!("{}{}", tpc_name(label.root), label.quality.label())
}

/// Returns what each rule found for a key change of a reading, given as its chords in order.
pub fn trace_key_change(change: &KeyChange, chords: &[Label]) -> Vec<Finding> {
    let (from, to) = (change.from.name(), change.to.name());
    if change.passage == Passage::ChangeOfMode {
        let tonic = tpc_name(change.to.tonic);
        return vec![Finding::new(CHANGE_OF_MODE.id, format!("{from} to {to}: the tonic stays {tonic}"))];
    }
    let before = &chords[change.point - 1];
    let passage = match change.passage {
        Passage::Pivot(_) => Finding::new(
            PIVOT_CHORD.id,
            format!(
                "the chord before it, {}, belongs to both keys: {} in {from} and {} in {to}",
                chord_name(before),
                figure_in(before, change.from),
                figure_in(before, change.to)
            ),
        ),
        _ => Finding::new(
            NO_COMMON_CHORD.id,
            format!(
                "the chord before it, {} ({} in {}), does not belong to both keys",
                chord_name(before),
                before.figure(),
                before.key.name()
            ),
        ),
    };
    vec![point_finding(change, &chords[change.point]), passage]
}

fn point_finding(change: &KeyChange, point: &Label) -> Finding {
    let (from, to) = (change.from.name(), change.to.name());
    let named = format!("{} in {to} ({})", point.figure(), chord_name(point));
    let found = if can_pivot(point.chord(), change.from, change.to) {
        format!("every chord read in {to} belongs to both keys, so the first of them, {named}, is taken")
    } else {
        format!("{named} is the first chord read in {to} that does not belong to both {from} and {to}")
    };
    Finding::new(POINT_OF_MODULATION.id, found)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modulation::key_changes;
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::{Chord, Quality};

    fn chord(key: &str, root: &str, quality: Quality) -> Label {
        let key = Key::parse(key, "major").unwrap();
        let root = tpc_from_name(root).unwrap();
        Label::new(key, None, Chord::new(root, quality), root)
    }

    fn findings(chords: &[Label]) -> Vec<String> {
        let change = key_changes(chords)[0];
        trace_key_change(&change, chords).into_iter().map(|finding| finding.found).collect()
    }

    #[test]
    fn a_pivot_is_traced_to_the_point_of_modulation_and_named_in_both_keys() {
        let chords = [chord("C", "C", Quality::Major), chord("G", "D", Quality::DominantSeventh)];
        assert_eq!(
            findings(&chords),
            vec![
                "V7 in G (DMm7) is the first chord read in G that does not belong to both C and G",
                "the chord before it, CM, belongs to both keys: I in C and IV in G"
            ]
        );
    }

    #[test]
    fn a_pivot_read_as_an_applied_chord_keeps_that_numeral_in_its_own_key() {
        let (c, f) = (Key::parse("C", "major").unwrap(), Key::parse("F", "major").unwrap());
        let root = tpc_from_name("C").unwrap();
        let applied = Label::new(c, Some(f), Chord::new(root, Quality::Major), root);
        let chords = [applied, chord("F", "C", Quality::DominantSeventh)];
        assert_eq!(
            findings(&chords)[1],
            "the chord before it, CM, belongs to both keys: V/IV in C and V in F"
        );
    }

    #[test]
    fn a_pivot_read_in_the_new_key_keeps_that_numeral_there() {
        let (c, f) = (Key::parse("C", "major").unwrap(), Key::parse("F", "major").unwrap());
        let root = tpc_from_name("F").unwrap();
        let applied =
            Label::new(f, Some(Key::parse("B-", "major").unwrap()), Chord::new(root, Quality::Major), root);
        let chords = [chord("C", "G", Quality::Major), applied, chord("F", "C", Quality::DominantSeventh)];
        assert_eq!((figure_in(&chords[1], c), figure_in(&chords[1], f)), ("IV".into(), "V/IV".into()));
    }

    #[test]
    fn a_change_without_a_pivot_names_the_chord_that_is_not_common() {
        let chords = [chord("C", "F", Quality::Major), chord("G", "D", Quality::Major)];
        assert_eq!(findings(&chords)[1], "the chord before it, FM (IV in C), does not belong to both keys");
    }
}
