//! Applies the cadence detector to the key layer's readings: those held at each moment, and the top reading.

use super::Cadence;
use super::detector::{Moment, detect};
use super::judgment::Judgment;
use crate::bench::runner::lagged_slice;
use crate::engine::model::{KeyHypothesisId, KeySegment};
use crate::engine::path::{best_segments, segments_of};
use crate::engine::search::Analysis;
use crate::score::slicing::Slice;

/// The fewest bars from the start of the piece, and from the last cadence heard, to a cadence
/// (`cadence.goal_of_passage`).
pub(super) const GOAL_BARS: usize = 2;

/// Returns the cadences in the readings held at each moment: at each slice, the reading of the best
/// hypothesis of the beam `lag` quarter notes later, as the benchmark reads key now and full now.
pub fn cadences_now(analysis: &Analysis, slices: &[Slice], lag: f64) -> Vec<Cadence> {
    let at_slice = |at: usize| {
        let best = analysis.layers.key.ranking(lagged_slice(slices, at, lag))?.first()?;
        let segments = recent_segments(analysis, best, at);
        let index = segments.iter().position(|s| s.heard.start as usize == at)?;
        detect(&Moment { segments: &segments, index, slices })
    };
    goals_of_passages((0..slices.len()).filter_map(at_slice), slices).iter().map(Judgment::cadence).collect()
}

/// Returns the cadences in the top reading, each judged on the segments that begin by `lag` quarter notes
/// after it opens.
pub fn cadences_top(analysis: &Analysis, slices: &[Slice], lag: f64) -> Vec<Cadence> {
    judgments_top(analysis, slices, lag).iter().map(Judgment::cadence).collect()
}

/// Returns the cadences in the reading of one hypothesis, judged as `cadences_top` judges the top reading.
pub fn cadences_of(
    analysis: &Analysis,
    slices: &[Slice],
    hypothesis: KeyHypothesisId,
    lag: f64,
) -> Vec<Cadence> {
    judgments_of(analysis, slices, hypothesis, lag).iter().map(Judgment::cadence).collect()
}

/// Returns the judgments behind `cadences_top`, in time order.
pub fn judgments_top(analysis: &Analysis, slices: &[Slice], lag: f64) -> Vec<Judgment> {
    let segments: Vec<KeySegment> =
        best_segments(analysis, slices).iter().map(|s| analysis.layers.segment(s.hypothesis)).collect();
    judgments_in(&segments, slices, lag)
}

/// Returns the judgments behind `cadences_of`, in time order.
pub fn judgments_of(
    analysis: &Analysis,
    slices: &[Slice],
    hypothesis: KeyHypothesisId,
    lag: f64,
) -> Vec<Judgment> {
    let segments: Vec<KeySegment> = segments_of(analysis, slices, hypothesis)
        .iter()
        .map(|s| analysis.layers.segment(s.hypothesis))
        .collect();
    judgments_in(&segments, slices, lag)
}

pub(super) fn judgments_in(segments: &[KeySegment], slices: &[Slice], lag: f64) -> Vec<Judgment> {
    let at_segment = |index: usize| {
        let at = segments[index].heard.start as usize;
        let horizon = lagged_slice(slices, at, lag);
        let heard = segments.partition_point(|s| s.heard.start as usize <= horizon);
        detect(&Moment { segments: &segments[..heard], index, slices })
    };
    goals_of_passages((0..segments.len()).filter_map(at_segment), slices)
}

/// Returns the segments of the hypothesis ending at `last` in time order, from the third segment before
/// slice `at` to the latest.
fn recent_segments(analysis: &Analysis, last: KeyHypothesisId, at: usize) -> Vec<KeySegment> {
    let mut segments = Vec::new();
    let mut earlier = 0;
    for hypothesis in analysis.layers.key.path_back(last) {
        let segment = analysis.layers.segment(hypothesis);
        earlier += usize::from((segment.heard.start as usize) < at);
        segments.push(segment);
        if earlier == 3 {
            break;
        }
    }
    segments.reverse();
    segments
}

/// Keeps the cadences that are goals of passages (`cadence.goal_of_passage`): none within the first
/// bars of the piece or within as many bars of the last cadence kept.
fn goals_of_passages(judgments: impl Iterator<Item = Judgment>, slices: &[Slice]) -> Vec<Judgment> {
    kept_goals(judgments, |judgment| judgment.cadence().slice, slices)
}

/// Keeps the cadences that `goals_of_passages` keeps, given the slice on which each arrives.
fn kept_goals<T>(
    cadences: impl Iterator<Item = T>,
    arrival: impl Fn(&T) -> usize,
    slices: &[Slice],
) -> Vec<T> {
    let mut kept: Vec<T> = Vec::new();
    for cadence in cadences {
        let measure = slices[arrival(&cadence)].measure;
        let since = kept.last().map_or(measure, |last| measure - slices[arrival(last)].measure);
        if since >= GOAL_BARS {
            kept.push(cadence);
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cadence::CadenceKind;
    use crate::theory::key::{Key, Mode};

    fn slice_in(measure: usize) -> Slice {
        Slice {
            start: measure as f64,
            duration: 1.0,
            notes: vec![],
            measure,
            metric_level: 4,
            phrase: 0,
            key_signature: None,
        }
    }

    /// Returns the measures of the cadences kept from cadences arriving in the given measures.
    fn kept_in(measures: &[usize]) -> Vec<usize> {
        let slices: Vec<Slice> = (0..8).map(slice_in).collect();
        let key = Key::new(0, Mode::Major);
        let cadences = measures.iter().map(|&slice| Cadence { slice, kind: CadenceKind::Pac, key });
        kept_goals(cadences, |c| c.slice, &slices).iter().map(|c| c.slice).collect()
    }

    #[test]
    fn a_cadence_within_two_bars_of_the_last_is_not_heard() {
        assert_eq!(kept_in(&[2, 3, 4]), vec![2, 4]);
    }

    #[test]
    fn no_cadence_is_heard_in_the_first_two_bars() {
        assert_eq!(kept_in(&[1, 2]), vec![2]);
    }
}
