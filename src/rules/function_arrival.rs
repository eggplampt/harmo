//! Whether the notes where a chord arrives sound like that chord, for the rules that pay a resolution.

use crate::pitch::pitch_class;
use crate::score::slicing::Slice;
use crate::theory::chord::{Chord, QUALITIES, Quality};

/// Reports whether the notes on the slice where `chord` arrives contradict it:
/// the bass struck there lies outside the chord, and the sounding notes spell another complete chord,
/// as in a deceptive progression, where V moves to a complete vi over the sixth degree.
pub fn contradicts(slice: &Slice, chord: Chord) -> bool {
    has_struck_bass_outside(slice, chord) && spells_other_chord(slice, chord)
}

/// Reports whether the lowest sounding note is struck on the slice and is not a member of the chord.
/// A bass held over from before, as a pedal or a suspension, does not count.
fn has_struck_bass_outside(slice: &Slice, chord: Chord) -> bool {
    slice.bass().is_some_and(|bass| bass.attacked && chord.member_index_enharmonic(bass.tpc).is_none())
}

/// Reports whether the sounding pitch classes are exactly those of a complete triad or seventh chord
/// on another root than the chord's.
fn spells_other_chord(slice: &Slice, chord: Chord) -> bool {
    let sounding = pitch_classes(slice.notes.iter().map(|note| note.tpc));
    let roots =
        slice.notes.iter().map(|note| note.tpc).filter(|&tpc| pitch_class(tpc) != pitch_class(chord.root));
    roots
        .flat_map(|root| SPELLED.iter().map(move |&quality| Chord::new(root, quality)))
        .any(|other| pitch_classes(other.members()) == sounding)
}

/// The triads and seventh chords, which the templates list before the augmented sixths.
const SPELLED: &[Quality] = QUALITIES.split_at(10).0;

/// Returns the set of pitch classes as a bit mask.
fn pitch_classes(tpcs: impl Iterator<Item = crate::pitch::Tpc>) -> u16 {
    tpcs.fold(0, |mask, tpc| mask | 1 << pitch_class(tpc))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::tpc_from_name;
    use crate::score::slicing::SliceNote;

    /// Returns a slice sounding the named notes, lowest first, struck unless marked `held`.
    fn slice_of(names: &[&str], held_bass: bool) -> Slice {
        let notes = names
            .iter()
            .enumerate()
            .map(|(index, name)| SliceNote {
                tpc: tpc_from_name(name).unwrap(),
                midi: 40 + 5 * index as i32,
                attacked: !(held_bass && index == 0),
                onset_level: 4,
                part: (names.len() - index) as u16,
                melody: false,
            })
            .collect();
        Slice {
            start: 0.0,
            duration: 1.0,
            notes,
            measure: 0,
            metric_level: 4,
            phrase: 0,
            key_signature: None,
            replaces_ending: None,
        }
    }

    fn a_major() -> Chord {
        Chord::new(tpc_from_name("A").unwrap(), Quality::Major)
    }

    #[test]
    fn a_complete_submediant_over_its_root_contradicts_the_tonic() {
        assert!(contradicts(&slice_of(&["F#", "A", "C#", "F#"], false), a_major()));
    }

    #[test]
    fn the_tonic_triad_does_not_contradict_the_tonic() {
        assert!(!contradicts(&slice_of(&["A", "E", "A", "C#"], false), a_major()));
    }

    #[test]
    fn a_submediant_sixth_over_the_tonic_does_not_contradict_it() {
        assert!(!contradicts(&slice_of(&["A", "C#", "F#", "A"], false), a_major()));
    }

    #[test]
    fn a_held_bass_does_not_contradict_the_chord_above_it() {
        assert!(!contradicts(&slice_of(&["F#", "A", "C#", "F#"], true), a_major()));
    }

    #[test]
    fn a_bass_appoggiatura_under_an_incomplete_chord_does_not_contradict_it() {
        assert!(!contradicts(&slice_of(&["B", "A", "C#"], false), a_major()));
    }
}
