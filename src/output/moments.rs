//! The moments of the analysis document: the reading that the listener held after each slice,
//! given as its changes from the reading held after the slice before.

use super::analysis::{ReadingOutput, reading_output};
use crate::engine::model::KeyHypothesisId;
use crate::engine::path::{SegmentReading, segments_of};
use crate::engine::ruleset::RuleSet;
use crate::engine::search::Analysis;
use crate::engine::trace::{Contribution, trace_segment};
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
    /// For a segment that the final reading does not keep, each rule's share of its score as held then.
    /// Rules whose share is zero are left out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trace: Option<Vec<RuleShareOutput>>,
}

/// One rule's contribution to a reading's score, summed over the rule's hooks.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct RuleShareOutput {
    pub rule: &'static str,
    pub weighted: f32,
}

/// What describing the moments needs besides the analysis.
pub struct MomentContext<'a> {
    pub slices: &'a [Slice],
    pub rules: &'a RuleSet,
    /// The segments of the final reading.
    pub top: &'a [SegmentReading],
}

/// Describes the reading held after each slice, in order.
pub fn moments_output(analysis: &Analysis, context: &MomentContext) -> Vec<MomentOutput> {
    let slices = context.slices;
    let mut held: Vec<SegmentReading> = Vec::new();
    let mut moments = Vec::with_capacity(slices.len());
    for at in 0..slices.len() {
        let segments = best_hypothesis_after(analysis, slices, at)
            .map_or(vec![], |hypothesis| segments_of(analysis, slices, hypothesis));
        let kept = shared_segments(&held, &segments);
        let listed = segments[kept..].iter().map(|segment| traced_held_segment(analysis, context, segment));
        moments.push(MomentOutput { segments: listed.collect() });
        held = segments;
    }
    moments
}

/// Describes a held segment, with its trace when the final reading does not keep it.
fn traced_held_segment(
    analysis: &Analysis,
    context: &MomentContext,
    segment: &SegmentReading,
) -> HeldSegmentOutput {
    let is_kept = context.top.iter().any(|top| keeps(top, segment));
    let trace =
        (!is_kept).then(|| shares_by_rule(&trace_segment(analysis, context.slices, context.rules, segment)));
    HeldSegmentOutput { trace, ..held_segment(segment) }
}

/// Reports whether a segment of the final reading keeps a held one:
/// the same reading begun at the same place, lasting at least as long.
fn keeps(top: &SegmentReading, held: &SegmentReading) -> bool {
    top.start == held.start && top.label == held.label && top.end >= held.end
}

/// Sums a trace's contributions by rule, in the order of each rule's first contribution,
/// and leaves out the rules whose share is zero.
fn shares_by_rule(trace: &[Contribution]) -> Vec<RuleShareOutput> {
    let mut shares: Vec<RuleShareOutput> = Vec::new();
    for contribution in trace {
        match shares.iter_mut().find(|share| share.rule == contribution.rule) {
            Some(share) => share.weighted += contribution.weighted,
            None => shares.push(RuleShareOutput { rule: contribution.rule, weighted: contribution.weighted }),
        }
    }
    shares.retain(|share| share.weighted != 0.0);
    shares
}

/// Returns the hypothesis whose reading is held after slice `at`: the best of the beam after it,
/// or after the last slice the best final hypothesis, which gives the final reading.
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
        trace: None,
    }
}

#[cfg(test)]
#[path = "moments_tests.rs"]
mod tests;
