//! The key changes of a reading, and the pivot chord through which each one passes.
//!
//! This reads a finished reading and adds nothing to any score.

pub mod rules;
pub mod trace;

use crate::theory::key::Key;
use crate::theory::label::Label;
use crate::theory::pivot::can_pivot;

/// How a reading passes from one key to the next.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Passage {
    /// Through a pivot chord, given by its index: the chord before the point of modulation,
    /// which is diatonic in both keys.
    Pivot(usize),
    /// Without a pivot chord: the chord before the point of modulation is not diatonic in both keys.
    NoCommonChord,
    /// Between two keys on the same tonic, which is a change of mode and not a modulation.
    ChangeOfMode,
}

/// A place where a reading changes key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KeyChange {
    /// The index of the first chord that the reading has in the new key.
    pub at: usize,
    pub from: Key,
    pub to: Key,
    /// The index of the point of modulation.
    pub point: usize,
    pub passage: Passage,
}

impl KeyChange {
    /// Returns the index of the pivot chord, if the change has one.
    pub fn pivot(&self) -> Option<usize> {
        match self.passage {
            Passage::Pivot(chord) => Some(chord),
            _ => None,
        }
    }
}

/// Lists the key changes of a reading, given as its chords in order.
pub fn key_changes(chords: &[Label]) -> Vec<KeyChange> {
    let changes_key = |&at: &usize| chords[at].key != chords[at - 1].key;
    (1..chords.len()).filter(changes_key).map(|at| key_change(chords, at)).collect()
}

fn key_change(chords: &[Label], at: usize) -> KeyChange {
    let (from, to) = (chords[at - 1].key, chords[at].key);
    let point = point_of_modulation(chords, at);
    let passage = if from.tonic == to.tonic {
        Passage::ChangeOfMode
    } else if can_pivot(chords[point - 1].chord(), from, to) {
        Passage::Pivot(point - 1)
    } else {
        Passage::NoCommonChord
    };
    KeyChange { at, from, to, point, passage }
}

/// Returns the index of the point of modulation of the key change at the chord `at`:
/// the first chord that the reading has in the new key and that is not a common chord of the two keys.
/// A reading may enter the new key on a common chord, so the point can lie after the change.
/// When every chord that the reading has in the new key is a common chord,
/// the first of them is the point, since the reading hears the new key from there.
fn point_of_modulation(chords: &[Label], at: usize) -> usize {
    let (from, to) = (chords[at - 1].key, chords[at].key);
    let mut in_new_key = chords[at..].iter().take_while(|chord| chord.key == to);
    let offset = in_new_key.position(|chord| !can_pivot(chord.chord(), from, to));
    at + offset.unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::{Chord, Quality};

    const MAJOR: Quality = Quality::Major;

    /// Builds a root-position chord read in a key, such as `("C", "G", MAJOR)` for V in C.
    /// A key in lower case is minor.
    fn chord(key: &str, root: &str, quality: Quality) -> Label {
        let mode = if key.starts_with(char::is_lowercase) { "minor" } else { "major" };
        let key = Key::parse(&key.to_uppercase(), mode).unwrap();
        let root = tpc_from_name(root).unwrap();
        Label::new(key, None, Chord::new(root, quality), root)
    }

    fn passages(chords: &[Label]) -> Vec<Passage> {
        key_changes(chords).iter().map(|change| change.passage).collect()
    }

    #[test]
    fn the_common_chord_before_the_first_chord_of_the_new_key_alone_is_the_pivot() {
        let chords = [chord("C", "G", MAJOR), chord("C", "C", MAJOR), chord("G", "F#", Quality::Diminished)];
        assert_eq!(passages(&chords), vec![Passage::Pivot(1)]);
    }

    #[test]
    fn a_reading_that_enters_the_new_key_on_the_common_chord_has_the_same_pivot() {
        let chords = [chord("C", "G", MAJOR), chord("G", "C", MAJOR), chord("G", "F#", Quality::Diminished)];
        assert_eq!(passages(&chords), vec![Passage::Pivot(1)]);
    }

    #[test]
    fn of_several_common_chords_the_last_before_the_point_of_modulation_is_the_pivot() {
        let chords = [
            chord("C", "C", MAJOR),
            chord("G", "A", Quality::Minor),
            chord("G", "E", Quality::Minor),
            chord("G", "D", Quality::DominantSeventh),
        ];
        assert_eq!(passages(&chords), vec![Passage::Pivot(2)]);
    }

    #[test]
    fn a_change_after_a_chord_of_the_old_key_alone_has_no_common_chord() {
        let chords = [chord("C", "F", MAJOR), chord("G", "D", MAJOR)];
        assert_eq!(passages(&chords), vec![Passage::NoCommonChord]);
    }

    #[test]
    fn a_change_between_keys_on_one_tonic_is_a_change_of_mode() {
        let chords = [chord("C", "C", MAJOR), chord("c", "C", Quality::Minor)];
        assert_eq!(passages(&chords), vec![Passage::ChangeOfMode]);
    }

    #[test]
    fn a_new_key_read_only_in_common_chords_takes_the_chord_before_the_change_as_pivot() {
        let chords = [chord("C", "A", Quality::Minor), chord("G", "G", MAJOR), chord("C", "F", MAJOR)];
        assert_eq!(key_changes(&chords)[0].passage, Passage::Pivot(0));
    }

    #[test]
    fn a_reading_in_one_key_has_no_key_changes() {
        assert_eq!(key_changes(&[chord("C", "C", MAJOR), chord("C", "G", MAJOR)]), vec![]);
    }
}
