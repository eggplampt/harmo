//! Judges whether an upper note outside a chord sounds over a bass that has just arrived as a member of that
//! chord, and resolves by step into it: a suspension or appoggiatura of the chord the bass arrives with.
//! The judgement looks no further ahead than the resolution of an ornamental figure may.

use crate::pitch::pitch_class;
use crate::rules::chord::ornament_figure::{LOOK_AHEAD, resolution};
use crate::score::slicing::{Slice, SliceNote};
use crate::theory::chord::Chord;

/// Returns whether `note`, an upper note of slice `index` outside `chord`, has sounded without a break since
/// a beat at metric level `level` or stronger, less than the look-ahead before, where the bass was struck on
/// a new pitch class that belongs to `chord`, and whether the note then moves by step to a member of `chord`.
pub fn is_arrival_figure(slices: &[Slice], index: usize, note: &SliceNote, chord: Chord, level: u8) -> bool {
    let is_member = |tpc| chord.member_index_enharmonic(tpc).is_some();
    let Some(arrival) = strong_onset_under(slices, index, note, level) else { return false };
    let is_recent = slices[index].start - slices[arrival].start < LOOK_AHEAD;
    let resolves = resolution(slices, index, note).is_some_and(|(_, to)| is_member(to.tpc));
    !is_member(note.tpc) && is_recent && resolves && is_arriving_bass(slices, arrival, note, is_member)
}

/// Returns the latest slice at or before `index`, at metric level `level` or stronger,
/// from which the note has sounded without a break until slice `index`.
fn strong_onset_under(slices: &[Slice], index: usize, note: &SliceNote, level: u8) -> Option<usize> {
    let mut at = index;
    loop {
        let here = slices[at].notes.iter().find(|n| n.midi == note.midi)?;
        if slices[at].metric_level >= level {
            return Some(at);
        }
        if here.attacked || at == 0 {
            return None;
        }
        at -= 1;
    }
}

/// Returns whether the bass of slice `index` lies below the note, is struck on another pitch class than
/// the bass of the slice before, and passes `is_member`.
fn is_arriving_bass(
    slices: &[Slice],
    index: usize,
    note: &SliceNote,
    is_member: impl Fn(i32) -> bool,
) -> bool {
    let Some(bass) = slices[index].bass() else { return false };
    let before = index.checked_sub(1).and_then(|i| slices[i].bass());
    let is_new = before.is_some_and(|b| pitch_class(b.tpc) != pitch_class(bass.tpc));
    bass.midi < note.midi && bass.attacked && is_new && is_member(bass.tpc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::tpc_from_name;

    fn note(name: &str, midi: i32, attacked: bool) -> SliceNote {
        SliceNote {
            tpc: tpc_from_name(name).unwrap(),
            midi,
            attacked,
            part: 0,
            melody: false,
            onset_level: 0,
        }
    }

    fn slice(start: f64, notes: Vec<SliceNote>, metric_level: u8) -> Slice {
        Slice {
            start,
            duration: 0.5,
            notes,
            measure: 0,
            metric_level,
            phrase: 0,
            key_signature: None,
            replaces_ending: None,
        }
    }

    /// F over G, then a downbeat where the bass leaps to C under the held F, which falls to E a beat later.
    fn suspension(bass: &str, bass_midi: i32) -> Vec<Slice> {
        vec![
            slice(0.0, vec![note("G", 43, true), note("F", 65, true)], 2),
            slice(1.0, vec![note(bass, bass_midi, true), note("F", 65, false)], 4),
            slice(2.0, vec![note(bass, bass_midi, false), note("E", 64, true)], 2),
        ]
    }

    fn c_major() -> Chord {
        Chord::new(tpc_from_name("C").unwrap(), crate::theory::chord::Quality::Major)
    }

    #[test]
    fn a_note_held_over_an_arriving_bass_that_resolves_into_its_chord_is_an_arrival_figure() {
        let slices = suspension("C", 48);
        assert!(is_arrival_figure(&slices, 1, &slices[1].notes[1], c_major(), 3));
    }

    #[test]
    fn a_note_held_over_a_bass_outside_the_chord_is_no_arrival_figure() {
        let slices = suspension("D", 50);
        assert!(!is_arrival_figure(&slices, 1, &slices[1].notes[1], c_major(), 3));
    }
}
