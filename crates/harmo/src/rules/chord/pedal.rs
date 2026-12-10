//! Finds the notes of a slice that a chord hears as a pedal point it leaves out.
//!
//! Kostka, Payne and Almén describe the pedal point as a tone that "begins as a chord tone, then
//! becomes an NCT as the harmonies around it change, and finally ends up as a chord tone" (2023, p. 210),
//! and Burstein and Straus as a tone sustained, usually in the bass, "as the chords around it change"
//! (2016, p. 286). The listener knows a pedal once a chord above it has changed while it stayed,
//! which is what a segment's held bass records.

use crate::engine::chord::hooks::ChordSliceContext;
use crate::engine::rule::Param;
use crate::pitch::Tpc;
use crate::score::slicing::SliceNote;
use crate::theory::chord::{Chord, QUALITIES, Quality};

/// What a rule asks of a held bass before it hears it as a pedal point.
#[derive(Clone, Copy)]
pub struct PedalTest {
    /// The share of a pedal note's evidence that the rule sets aside.
    pub discount: f32,
    /// Whether the held bass must have begun as a member of the first chord over it.
    pub from_chord_tone: bool,
    /// Whether a held bass that completes the chord above it as its root is heard as that root, not as a pedal.
    pub root_test: bool,
}

impl PedalTest {
    /// Reads the test from a rule's three pedal parameters, in the order discount, chord tone, root.
    pub fn read([discount, from_chord_tone, root_test]: [Param; 3], params: &[f64]) -> PedalTest {
        PedalTest {
            discount: discount.read(params) as f32,
            from_chord_tone: from_chord_tone.read(params) != 0.0,
            root_test: root_test.read(params) != 0.0,
        }
    }

    /// Returns how much a note counts: 1 less the discount where it is a pedal the chord leaves out, and 1 otherwise.
    pub fn weight(self, context: &ChordSliceContext, note: &SliceNote) -> f32 {
        if self.discount > 0.0 && self.is_pedal_note(context, note) { 1.0 - self.discount } else { 1.0 }
    }

    /// Reports whether a note is the segment's held bass, or a doubling of it below every other pitch class,
    /// while the held bass is still the slice's lowest note and the chord leaves its pitch class out.
    pub fn is_pedal_note(self, context: &ChordSliceContext, note: &SliceNote) -> bool {
        let Some(held) = context.held_bass else { return false };
        let is_known = held.began_as_chord_tone || !self.from_chord_tone;
        let is_root = self.root_test && is_root_below(held.tpc, context.chord);
        let is_lowest = context.slice.bass().is_some_and(|bass| bass.midi == held.midi);
        let is_outside = context.chord.member_index_enharmonic(held.tpc).is_none();
        let pitch_class = held.midi.rem_euclid(12);
        let is_other = |n: &&SliceNote| n.midi.rem_euclid(12) != pitch_class;
        let ceiling = context.slice.notes.iter().filter(is_other).map(|n| n.midi).min().unwrap_or(i32::MAX);
        let is_doubling = note.midi.rem_euclid(12) == pitch_class && note.midi < ceiling;
        is_known && !is_root && is_lowest && is_outside && is_doubling
    }
}

/// Reports whether a note below a chord would make, with the chord's members, one chord rooted on the note,
/// as G under B, D and F makes a dominant seventh.
fn is_root_below(note: Tpc, chord: Chord) -> bool {
    let rooted = |quality: &Quality| {
        let below = Chord::new(note, *quality);
        chord.members().all(|m| below.member_index_enharmonic(m).is_some())
    };
    // The augmented sixths, last among the qualities, are not rooted on their bass.
    QUALITIES[..10].iter().any(rooted)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::model::HeldBass;
    use crate::pitch::tpc_from_name;
    use crate::score::slicing::Slice;

    const TEST: PedalTest = PedalTest { discount: 1.0, from_chord_tone: true, root_test: true };

    fn note(name: &str, midi: i32) -> SliceNote {
        SliceNote {
            tpc: tpc_from_name(name).unwrap(),
            midi,
            attacked: true,
            part: 0,
            melody: false,
            onset_level: 0,
        }
    }

    /// A dominant seventh on F (A, E-flat, F) over a held B-flat.
    fn slices() -> Vec<Slice> {
        let notes = vec![note("Bb", 34), note("A", 57), note("Eb", 63), note("F", 65)];
        vec![Slice {
            start: 0.0,
            duration: 1.0,
            notes,
            measure: 0,
            metric_level: 0,
            phrase: 0,
            key_signature: None,
            replaces_ending: None,
        }]
    }

    fn held(began_as_chord_tone: bool) -> Option<HeldBass> {
        Some(HeldBass { midi: 34, tpc: tpc_from_name("Bb").unwrap(), began_as_chord_tone })
    }

    fn is_pedal(chord: Chord, held_bass: Option<HeldBass>, test: PedalTest) -> bool {
        let slices = slices();
        let context = ChordSliceContext::at(&slices, 0, chord, false).over(held_bass);
        test.is_pedal_note(&context, &slices[0].notes[0])
    }

    fn chord(root: &str, quality: Quality) -> Chord {
        Chord::new(tpc_from_name(root).unwrap(), quality)
    }

    #[test]
    fn a_held_bass_outside_the_chord_is_a_pedal() {
        assert!(is_pedal(chord("F", Quality::DominantSeventh), held(true), TEST));
    }

    #[test]
    fn a_held_root_under_its_upper_notes_is_not_a_pedal() {
        assert!(!is_pedal(chord("D", Quality::Diminished), held(true), TEST));
    }

    #[test]
    fn a_held_root_under_its_upper_notes_is_a_pedal_without_the_root_test() {
        let test = PedalTest { root_test: false, ..TEST };
        assert!(is_pedal(chord("D", Quality::Diminished), held(true), test));
    }

    #[test]
    fn a_held_bass_inside_the_chord_is_not_set_aside() {
        assert!(!is_pedal(chord("Bb", Quality::MajorSeventh), held(true), TEST));
    }

    #[test]
    fn a_bass_that_was_not_held_is_not_a_pedal() {
        assert!(!is_pedal(chord("F", Quality::DominantSeventh), None, TEST));
    }

    #[test]
    fn a_held_bass_that_began_outside_a_chord_is_not_a_pedal_when_the_test_asks() {
        assert!(!is_pedal(chord("F", Quality::DominantSeventh), held(false), TEST));
    }

    #[test]
    fn a_held_bass_that_began_outside_a_chord_is_a_pedal_when_the_test_does_not_ask() {
        let test = PedalTest { from_chord_tone: false, ..TEST };
        assert!(is_pedal(chord("F", Quality::DominantSeventh), held(false), test));
    }
}
