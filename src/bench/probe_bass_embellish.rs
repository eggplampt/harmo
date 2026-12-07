//! The round 14 marks of an embellishing chord (Kostka, Payne and Almén 2023, pp. 106, 118–119, 137),
//! read for the round 17 bass probe on a run of equal labels: the bass enters the chord by step,
//! leaves it by step or back to the bass before within two quarter notes, the onset falls below
//! the beat, and the same chord stands on both sides.

use super::frames::FRAME;
use super::probe_succession_score::has_same_root;
use crate::score::slicing::Slice;
use crate::theory::label::Label;

/// The furthest the next chord may begin from the onset, in quarter notes.
const LOOKAHEAD: f64 = 2.0;

/// Counts the marks of an embellishing chord that the run of labels covering `frame` shows.
pub fn embellishing(
    slices: &[Slice],
    frame_slices: &[usize],
    labels: &[Option<Label>],
    frame: usize,
) -> String {
    let Some(label) = labels[frame] else { return "unlabeled".into() };
    let same = |f: &usize| labels[*f].is_some_and(|l| l == label);
    let start = (0..=frame).rev().take_while(same).last().unwrap_or(frame);
    let end = (frame..labels.len()).take_while(same).last().unwrap_or(frame) + 1;
    let bass = |f: usize| slices[frame_slices[f]].bass().map(|n| n.midi);
    let before = (0..start).rev().find_map(bass);
    let (here, after) = (bass(start), (end < labels.len()).then(|| bass(end)).flatten());
    let is_step =
        |a: Option<i32>, b: Option<i32>| a.zip(b).is_some_and(|(a, b)| (1..=2).contains(&a.abs_diff(b)));
    let is_short = (end - start) as f64 * FRAME <= LOOKAHEAD;
    let sides = start > 0 && end < labels.len();
    let marks = [
        is_step(before, here),
        is_short && (is_step(here, after) || (after.is_some() && after == before)),
        slices[frame_slices[start]].metric_level < 2,
        sides
            && labels[start - 1]
                .zip(labels[end])
                .is_some_and(|(a, b)| has_same_root(&a, &b) && a.key == b.key),
    ];
    match marks.iter().filter(|&&m| m).count() {
        4 => "all four".into(),
        3 => "three".into(),
        _ => "two or fewer".into(),
    }
}
