//! Applies the cadence detector to the key layer's readings: those held at each moment, and the top reading.

use super::detector::{Moment, detect};
use super::judgment::Judgment;
use super::repeats::{bars_between, first_endings, heard_segments, is_replaced, replaced_by};
use super::standing::prolongs_dominant;
use super::{Cadence, CadenceKind};
use crate::bench::runner::lagged_slice;
use crate::engine::model::{KeyHypothesisId, KeySegment};
use crate::engine::path::{best_segments, segments_of};
use crate::engine::search::Analysis;
use crate::score::slicing::Slice;
use std::borrow::Cow;
use std::ops::Range;

/// The fewest bars from the start of the piece, and from the last cadence heard, to a cadence
/// (`cadence.goal_of_passage`).
pub(super) const GOAL_BARS: usize = 2;

/// Returns the cadences in the readings held at each moment: at each slice, the reading of the best
/// hypothesis of the beam `lag` quarter notes later, as the benchmark reads key now and full now.
/// A cadence is kept as it is heard; one that a later cadence replaces under `cadence.goal_of_passage`
/// was still heard until then.
pub fn cadences_now(analysis: &Analysis, slices: &[Slice], lag: f64) -> Vec<Cadence> {
    let first_endings = first_endings(slices);
    let at_slice = |at: usize, heard_until: f64, endings: &[Arrival]| {
        let best = analysis.layers.key.ranking(lagged_slice(slices, at, lag))?.first()?;
        let replaced = replaced_by(&first_endings, at);
        let segments = recent_segments(analysis, best, at, replaced);
        let segments =
            if replaced.is_empty() { segments } else { heard_segments(&segments, slices, replaced) };
        let index = segments.iter().position(|s| s.heard.start as usize == at)?;
        detect(&Moment { segments: &segments, index, slices, heard_until, endings })
    };
    let first: Vec<Judgment> = (0..slices.len()).filter_map(|at| at_slice(at, NOTHING_HEARD, &[])).collect();
    let endings = arrivals(&first, slices, lag);
    let judged = (0..slices.len()).filter_map(|at| at_slice(at, slices[at].start + lag, &endings));
    let arrival = |judgment: &Judgment| (judgment.cadence().slice, judgment.kind);
    goals_as_heard(judged, arrival, slices).iter().map(Judgment::cadence).collect()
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
    let endings = arrivals_in(segments, slices, lag);
    let judged = judged_as_heard(segments, slices, lag, (f64::INFINITY, &endings));
    goals_of_passages(judged.into_iter(), slices)
}

/// Judges each moment at which a segment opens as the listener hears the segments then (see `repeats`),
/// on the segments heard `lag` quarter notes later, with the music heard until `heard_until` and the
/// cadences heard before.
fn judged_as_heard(
    segments: &[KeySegment],
    slices: &[Slice],
    lag: f64,
    hearing: (f64, &[Arrival]),
) -> Vec<Judgment> {
    let mut judged = Vec::new();
    for (heard, opening) in stretches(segments, slices) {
        judged.extend(opening.filter_map(|index| judged_at(&heard, (index, lag), slices, hearing)));
    }
    judged
}

/// Splits the piece at the start of each later ending, and returns for each stretch the segments as the
/// listener hears them there and the indices, among them, of those that open in the stretch.
fn stretches<'a>(segments: &'a [KeySegment], slices: &[Slice]) -> Vec<(Cow<'a, [KeySegment]>, Range<usize>)> {
    let first_endings = first_endings(slices);
    let starts: Vec<usize> =
        std::iter::once(0).chain(first_endings.iter().map(|ending| ending.end)).collect();
    let stretch = |(count, &from): (usize, &usize)| {
        let to = starts.get(count + 1).copied().unwrap_or(usize::MAX);
        let heard: Cow<[KeySegment]> = match count {
            0 => Cow::Borrowed(segments),
            _ => Cow::Owned(heard_segments(segments, slices, &first_endings[..count])),
        };
        let opening = |bound: usize| heard.partition_point(|s| (s.heard.start as usize) < bound);
        let range = opening(from)..opening(to);
        (heard, range)
    };
    starts.iter().enumerate().map(stretch).collect()
}

/// Returns the cadences of a reading as each is first heard, before `cadence.restated_beginning` and
/// `cadence.goal_of_passage` apply, judged on the segments that begin by `lag` quarter notes after each.
pub fn arrivals_in(segments: &[KeySegment], slices: &[Slice], lag: f64) -> Vec<Arrival> {
    let first = judged_as_heard(segments, slices, lag, (NOTHING_HEARD, &[]));
    arrivals(&first, slices, lag)
}

/// Judges the moment at which segment `index` opens, on the segments heard `lag` quarter notes later,
/// with the music heard until `heard_until` and the cadences heard before.
fn judged_at(
    segments: &[KeySegment],
    (index, lag): (usize, f64),
    slices: &[Slice],
    (heard_until, endings): (f64, &[Arrival]),
) -> Option<Judgment> {
    let horizon = lagged_slice(slices, segments[index].heard.start as usize, lag);
    let heard = segments.partition_point(|s| s.heard.start as usize <= horizon);
    detect(&Moment { segments: &segments[..heard], index, slices, heard_until, endings })
}

/// A time before any music, at which no restatement has been heard: the cadences judged with it are those
/// heard before `cadence.restated_beginning` is applied.
const NOTHING_HEARD: f64 = f64::NEG_INFINITY;

/// A cadence as first heard, before `cadence.restated_beginning` and `cadence.goal_of_passage` apply:
/// the slice on which it arrives, its type, and the time by which the listener has heard it.
#[derive(Clone, Copy, Debug)]
pub struct Arrival {
    pub slice: usize,
    pub kind: CadenceKind,
    pub heard_at: f64,
}

/// Returns the cadences of the judgments as first heard, each heard `lag` quarter notes after it arrives.
fn arrivals(judgments: &[Judgment], slices: &[Slice], lag: f64) -> Vec<Arrival> {
    let arrival = |judgment: &Judgment| {
        let slice = judgment.cadence().slice;
        Arrival { slice, kind: judgment.kind, heard_at: slices[slice].start + lag }
    };
    judgments.iter().map(arrival).collect()
}

/// Returns the times at which the cadences heard by `time` arrive, among those `cadence.goal_of_passage`
/// keeps when only they have been heard: a later cadence that has not yet sounded cannot replace one.
pub(super) fn endings_heard_by(arrivals: &[Arrival], slices: &[Slice], time: f64) -> Vec<f64> {
    let heard = arrivals.iter().take_while(|arrival| arrival.heard_at <= time + 1e-6);
    let kept = kept_goals(heard, |arrival| (arrival.slice, arrival.kind), slices);
    kept.iter().map(|arrival| slices[arrival.slice].start).collect()
}

/// Returns the arrivals of the half cadences heard by `time`, among those `endings_heard_by` keeps.
pub(super) fn half_cadences_heard_by(arrivals: &[Arrival], slices: &[Slice], time: f64) -> Vec<f64> {
    let heard = arrivals.iter().take_while(|arrival| arrival.heard_at <= time + 1e-6);
    let kept = kept_goals(heard, |arrival| (arrival.slice, arrival.kind), slices);
    let halves = kept.iter().filter(|arrival| arrival.kind == CadenceKind::Half);
    halves.map(|arrival| slices[arrival.slice].start).collect()
}

/// Returns the segments of the hypothesis ending at `last` in time order, from the third segment before
/// slice `at` to the latest, and further back while the earlier segments prolong a dominant, so that a
/// standing on the dominant can be followed back to its half cadence.
/// The segments of the first endings that the listener has heard replaced do not count.
fn recent_segments(
    analysis: &Analysis,
    last: KeyHypothesisId,
    at: usize,
    replaced: &[Range<usize>],
) -> Vec<KeySegment> {
    let mut segments = Vec::new();
    let mut earlier = 0;
    for hypothesis in analysis.layers.key.path_back(last) {
        let segment = analysis.layers.segment(hypothesis);
        let start = segment.heard.start as usize;
        earlier += usize::from(start < at && !is_replaced(replaced, start));
        segments.push(segment);
        if earlier >= 3 && !prolongs_own_dominant(&segment) {
            break;
        }
    }
    segments.reverse();
    segments
}

/// Returns whether the segment prolongs the dominant of its own key (see `prolongs_dominant`).
pub(super) fn prolongs_own_dominant(segment: &KeySegment) -> bool {
    prolongs_dominant(segment, segment.function.key)
}

/// Keeps the cadences that are goals of passages (`cadence.goal_of_passage`): none within the first
/// bars of the piece or within as many bars of the last cadence kept.
fn goals_of_passages(judgments: impl Iterator<Item = Judgment>, slices: &[Slice]) -> Vec<Judgment> {
    kept_goals(judgments, |judgment| (judgment.cadence().slice, judgment.kind), slices)
}

/// Returns every cadence that `goals_of_passages` keeps at the moment it is heard, in order, including
/// those that a later cadence replaces: a cadence is heard as a goal until the one that replaces it sounds.
fn goals_as_heard<T>(
    cadences: impl Iterator<Item = T>,
    arrival: impl Fn(&T) -> (usize, CadenceKind),
    slices: &[Slice],
) -> Vec<T> {
    let first_endings = first_endings(slices);
    let mut heard: Vec<T> = Vec::new();
    for cadence in cadences {
        let replaced = replaced_by(&first_endings, arrival(&cadence).0);
        let last = last_heard(&heard, &arrival, replaced).map(|index| arrival(&heard[index]));
        if is_goal(last, arrival(&cadence), slices, replaced).is_some() {
            heard.push(cadence);
        }
    }
    heard
}

/// Keeps the cadences that `goals_of_passages` keeps, given the slice on which each arrives and its type.
/// A cadence within the bars of the last one kept replaces it when it closes more strongly, since the
/// passage then reaches its goal only with the later cadence. A cadence in a later ending follows, as the
/// listener hears it, the cadences before the first ending, and one that replaces such a cadence leaves it
/// in place when a cadence of the first ending came after it, since it was heard as a goal before the repeat.
fn kept_goals<T>(
    cadences: impl Iterator<Item = T>,
    arrival: impl Fn(&T) -> (usize, CadenceKind),
    slices: &[Slice],
) -> Vec<T> {
    let first_endings = first_endings(slices);
    let mut kept: Vec<T> = Vec::new();
    for cadence in cadences {
        let replaced = replaced_by(&first_endings, arrival(&cadence).0);
        let last = last_heard(&kept, &arrival, replaced);
        let is_latest = last.is_some() && last == kept.len().checked_sub(1);
        match is_goal(last.map(|index| arrival(&kept[index])), arrival(&cadence), slices, replaced) {
            Some(Goal::Replacing) if is_latest => *kept.last_mut().unwrap() = cadence,
            Some(_) => kept.push(cadence),
            None => {}
        }
    }
    kept
}

/// Returns the index of the last cadence that the listener hears before a later one: the last that lies in
/// none of the first endings that the later one's ending has replaced.
fn last_heard<T>(
    cadences: &[T],
    arrival: impl Fn(&T) -> (usize, CadenceKind),
    replaced: &[Range<usize>],
) -> Option<usize> {
    cadences.iter().rposition(|cadence| !is_replaced(replaced, arrival(cadence).0))
}

/// How a cadence that `cadence.goal_of_passage` keeps relates to the last one kept.
enum Goal {
    /// It ends a passage of its own.
    New,
    /// It replaces the last one kept, which it follows within the bars and closes more strongly.
    Replacing,
}

/// Returns whether `cadence.goal_of_passage` keeps a cadence arriving at `arrival`, given the last cadence
/// kept, and how; `None` when it does not.
fn is_goal(
    last: Option<(usize, CadenceKind)>,
    (slice, kind): (usize, CadenceKind),
    slices: &[Slice],
    replaced: &[Range<usize>],
) -> Option<Goal> {
    let measure = slices[slice].measure;
    let since = last.map_or(measure, |(last, _)| bars_between(slices, replaced, last, slice));
    if since >= GOAL_BARS {
        Some(Goal::New)
    } else if last.is_some_and(|(_, last_kind)| supersedes(kind, last_kind)) {
        Some(Goal::Replacing)
    } else {
        None
    }
}

/// How strongly a cadence closes: a perfect authentic cadence most, then an imperfect one, then a half
/// or deceptive cadence, which leave the passage open.
fn supersedes(later: CadenceKind, earlier: CadenceKind) -> bool {
    use CadenceKind::*;
    matches!((earlier, later), (Iac, Pac) | (Deceptive, Pac) | (Deceptive, Iac))
}

#[cfg(test)]
mod tests {
    use super::*;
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
            replaces_ending: None,
        }
    }

    /// Returns the measures of the cadences kept from perfect authentic cadences arriving in the given measures.
    fn kept_in(measures: &[usize]) -> Vec<usize> {
        let kinds: Vec<(usize, CadenceKind)> = measures.iter().map(|&m| (m, CadenceKind::Pac)).collect();
        kept_kinds(&kinds).iter().map(|&(measure, _)| measure).collect()
    }

    /// Returns the cadences kept from cadences of the given types arriving in the given measures.
    fn kept_kinds(cadences: &[(usize, CadenceKind)]) -> Vec<(usize, CadenceKind)> {
        let slices: Vec<Slice> = (0..8).map(slice_in).collect();
        let key = Key::new(0, Mode::Major);
        let cadences = cadences.iter().map(|&(slice, kind)| Cadence { slice, kind, key });
        kept_goals(cadences, |c| (c.slice, c.kind), &slices).iter().map(|c| (c.slice, c.kind)).collect()
    }

    #[test]
    fn a_cadence_in_a_second_ending_a_bar_after_the_first_endings_is_heard() {
        let mut slices: Vec<Slice> = (0..8).map(slice_in).collect();
        slices[5].replaces_ending = Some(4);
        let key = Key::new(0, Mode::Major);
        let cadences = [2, 4, 5].map(|slice| Cadence { slice, kind: CadenceKind::Pac, key });
        let kept = kept_goals(cadences.into_iter(), |c| (c.slice, c.kind), &slices);
        assert_eq!(kept.iter().map(|c| c.slice).collect::<Vec<_>>(), vec![2, 4, 5]);
    }

    #[test]
    fn a_perfect_cadence_soon_after_an_imperfect_one_replaces_it() {
        let kept = kept_kinds(&[(2, CadenceKind::Iac), (3, CadenceKind::Pac)]);
        assert_eq!(kept, vec![(3, CadenceKind::Pac)]);
    }

    #[test]
    fn a_cadence_that_a_later_one_replaces_was_heard_until_then() {
        let slices: Vec<Slice> = (0..8).map(slice_in).collect();
        let cadences = [(2, CadenceKind::Iac), (3, CadenceKind::Pac)];
        assert_eq!(goals_as_heard(cadences.into_iter(), |&c| c, &slices), cadences.to_vec());
    }

    #[test]
    fn a_perfect_cadence_soon_after_a_half_cadence_does_not_replace_it() {
        let kept = kept_kinds(&[(2, CadenceKind::Half), (3, CadenceKind::Pac)]);
        assert_eq!(kept, vec![(2, CadenceKind::Half)]);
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
