//! The moments of the analysis document: the reading that the listener held after each slice,
//! given as its changes from the reading held after the slice before.

use super::analysis::{ReadingOutput, reading_output};
use crate::engine::model::KeyHypothesisId;
use crate::engine::path::{SegmentReading, segments_of};
use crate::engine::search::Analysis;
use crate::score::slicing::Slice;
use serde::Serialize;

/// The reading held after one slice: the segments of the best hypothesis of the beam,
/// from the first that the reading held after the slice before does not have.
/// The earlier segments are those of that reading which begin before the first one listed.
#[derive(Serialize)]
pub struct MomentOutput {
    pub segments: Vec<HeldSegmentOutput>,
}

/// A segment of the reading held at a moment.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct HeldSegmentOutput {
    pub start: f64,
    pub end: f64,
    pub reading: ReadingOutput,
}

/// Describes the reading held after each slice, in order.
pub fn moments_output(analysis: &Analysis, slices: &[Slice]) -> Vec<MomentOutput> {
    let mut held: Vec<SegmentReading> = Vec::new();
    let mut moments = Vec::with_capacity(slices.len());
    for at in 0..slices.len() {
        let segments = best_hypothesis_after(analysis, slices, at)
            .map_or(vec![], |hypothesis| segments_of(analysis, slices, hypothesis));
        let kept = shared_segments(&held, &segments);
        moments.push(MomentOutput { segments: segments[kept..].iter().map(held_segment).collect() });
        held = segments;
    }
    moments
}

/// Returns the hypothesis whose reading is held after slice `at`: the best of the beam after it,
/// or after the last slice the best final hypothesis, which gives the top reading.
pub fn best_hypothesis_after(analysis: &Analysis, slices: &[Slice], at: usize) -> Option<KeyHypothesisId> {
    let is_last = at + 1 == slices.len();
    let top = analysis.ranking.first().map(|&(hypothesis, _)| hypothesis).filter(|_| is_last);
    top.or_else(|| analysis.layers.key.ranking(at)?.first())
}

/// Counts the leading segments of `current` that `previous` has with the same start, end and reading.
fn shared_segments(previous: &[SegmentReading], current: &[SegmentReading]) -> usize {
    let is_same = |(a, b): &(&SegmentReading, &SegmentReading)| {
        a.start == b.start
            && a.end == b.end
            && a.label == b.label
            && a.reading.function.category == b.reading.function.category
    };
    previous.iter().zip(current).take_while(is_same).count()
}

fn held_segment(segment: &SegmentReading) -> HeldSegmentOutput {
    HeldSegmentOutput {
        start: segment.start,
        end: segment.end,
        reading: reading_output(&segment.label, segment.reading.function.category),
    }
}

#[cfg(test)]
#[path = "moments_tests.rs"]
mod tests;
