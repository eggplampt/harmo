//! Judges, from a note's melodic context and metre alone, whether it makes an ornamental figure.
//! The judgement names no chord, so every chord reading of a slice hears the same figures.

use crate::score::slicing::{Slice, SliceNote};

/// How far past the start of the slice the judgement may look for a note's resolution, in quarter notes.
const LOOK_AHEAD: f64 = 2.0;

/// The ornamental figures a sounding note can be judged to make without naming a chord.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrnamentFigure {
    /// Attacked off the beat, approached by step from a note just released and left by step,
    /// as a passing or neighboring tone is.
    Passing,
    /// Held into a stronger beat and resolved down by step.
    Suspension,
}

/// Returns the figure that note `note` of slice `index` makes, if any.
/// It looks ahead no further than `LOOK_AHEAD` for the note's resolution.
pub fn ornament_figure(slices: &[Slice], index: usize, note: &SliceNote) -> Option<OrnamentFigure> {
    let slice = &slices[index];
    let resolution = resolution_step(slices, index, note)?;
    let is_suspended = !note.attacked && slice.metric_level >= 2 && slice.metric_level > note.onset_level;
    if is_suspended {
        return (resolution < 0).then_some(OrnamentFigure::Suspension);
    }
    let is_weak = note.onset_level < 2 && slice.metric_level < 2;
    (is_weak && is_approached_by_step(slices, index, note)).then_some(OrnamentFigure::Passing)
}

/// Returns the signed step, in semitones, to a note attacked where this note is released,
/// if the release falls within the look-ahead and such a note lies one or two semitones away.
fn resolution_step(slices: &[Slice], index: usize, note: &SliceNote) -> Option<i32> {
    let limit = slices[index].start + LOOK_AHEAD;
    let release = slices[index + 1..]
        .iter()
        .take_while(|s| s.start <= limit)
        .find(|s| !s.notes.iter().any(|n| n.midi == note.midi && !n.attacked))?;
    let steps = release.notes.iter().filter(|n| n.attacked).map(|n| n.midi - note.midi);
    steps.filter(|step| (1..=2).contains(&step.abs())).min_by_key(|step| step.abs())
}

/// Returns whether the slice before the note's onset sounds a note a step away that stops at the onset.
fn is_approached_by_step(slices: &[Slice], index: usize, note: &SliceNote) -> bool {
    let onset = onset_index(slices, index, note);
    let Some(before) = onset.checked_sub(1).map(|i| &slices[i]) else { return false };
    let continues = |midi: i32| slices[onset].notes.iter().any(|n| n.midi == midi && !n.attacked);
    before.notes.iter().any(|n| (1..=2).contains(&(n.midi - note.midi).abs()) && !continues(n.midi))
}

/// Returns the index of the slice in which the note sounding in slice `index` was attacked.
fn onset_index(slices: &[Slice], index: usize, note: &SliceNote) -> usize {
    let mut onset = index;
    while onset > 0 && !slices[onset].notes.iter().any(|n| n.midi == note.midi && n.attacked) {
        onset -= 1;
    }
    onset
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(midi: i32, attacked: bool, onset_level: u8) -> SliceNote {
        SliceNote { tpc: 0, midi, attacked, onset_level }
    }

    fn slice(start: f64, notes: Vec<SliceNote>, metric_level: u8) -> Slice {
        Slice { start, duration: 0.5, notes, measure: 0, metric_level, phrase: 0, key_signature: None }
    }

    /// C, D, E in eighth notes over a held bass, with D off the beat.
    fn passing_line() -> Vec<Slice> {
        vec![
            slice(0.0, vec![note(48, true, 4), note(60, true, 4)], 4),
            slice(0.5, vec![note(48, false, 4), note(62, true, 1)], 1),
            slice(1.0, vec![note(48, false, 4), note(64, true, 2)], 2),
        ]
    }

    #[test]
    fn a_weak_note_between_steps_is_passing() {
        let slices = passing_line();
        assert_eq!(ornament_figure(&slices, 1, &slices[1].notes[1]), Some(OrnamentFigure::Passing));
    }

    #[test]
    fn a_held_note_that_moves_on_is_not_passing() {
        let slices = passing_line();
        assert_eq!(ornament_figure(&slices, 1, &slices[1].notes[0]), None);
    }

    #[test]
    fn a_note_held_into_a_beat_and_resolved_down_by_step_is_a_suspension() {
        let slices = vec![
            slice(0.0, vec![note(48, true, 2), note(65, true, 1)], 1),
            slice(0.5, vec![note(43, true, 2), note(65, false, 1)], 2),
            slice(1.0, vec![note(43, false, 2), note(64, true, 1)], 1),
        ];
        assert_eq!(ornament_figure(&slices, 1, &slices[1].notes[1]), Some(OrnamentFigure::Suspension));
    }

    #[test]
    fn a_note_held_into_a_beat_and_rising_is_no_suspension() {
        let slices = vec![
            slice(0.0, vec![note(65, true, 1)], 1),
            slice(0.5, vec![note(65, false, 1)], 2),
            slice(1.0, vec![note(67, true, 1)], 1),
        ];
        assert_eq!(ornament_figure(&slices, 1, &slices[1].notes[0]), None);
    }
}
