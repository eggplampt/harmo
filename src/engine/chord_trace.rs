//! Re-evaluates the chord layer's scoring hooks on one segment of a chord hypothesis.

use super::chord_hooks::{
    ChordCloseContext, ChordHistory, ChordHook, ChordSliceContext, ChordSliceFn, ChordTransitionContext,
    members_sounding,
};
use super::finding::{Explainer, Finding};
use super::layers::Layers;
use super::model::{ChordHypothesisId, ChordSegment};
use crate::score::slicing::Slice;

/// What the chord layer's hooks received when they scored one segment.
pub struct ChordTrace<'a> {
    slices: &'a [Slice],
    /// Index of the first slice in the segment, and one past the last.
    span: (usize, usize),
    segment: &'a ChordSegment,
    transition: ChordTransitionContext<'a>,
    /// The chord segments up to this one, beginning with this segment.
    history: ChordHistory<'a>,
}

impl<'a> ChordTrace<'a> {
    /// Returns what the hooks received for the segment that a chord hypothesis ends in,
    /// given the segment's span of slices.
    pub fn of(
        layers: &'a Layers,
        slices: &'a [Slice],
        last: ChordHypothesisId,
        span: (usize, usize),
    ) -> Self {
        let hypothesis = layers.chord.get(last);
        let segment = &hypothesis.unit;
        let previous = (hypothesis.previous != ChordHypothesisId::NONE)
            .then(|| &layers.chord.get(hypothesis.previous).unit);
        let transition = ChordTransitionContext {
            previous,
            next: segment.chord,
            slice: &slices[span.0],
            history: ChordHistory::new(layers, slices, hypothesis.previous),
        };
        let history = ChordHistory::new(layers, slices, last);
        ChordTrace { slices, span, segment, transition, history }
    }

    /// Returns a scoring hook's unweighted evidence for the segment, or `None` for a hook that does not score.
    pub fn raw(&self, hook: ChordHook, params: &[f64]) -> Option<f32> {
        let (first, end) = self.span;
        Some(match hook {
            ChordHook::Slice(f) => self.slice_sum(f, params),
            ChordHook::Transition(f) => f(&self.transition, params),
            ChordHook::Close(f) => {
                let (slices, next_slice, history) =
                    (&self.slices[first..end], self.slices.get(end), self.history);
                f(&ChordCloseContext { segment: self.segment, slices, next_slice, history }, params)
            }
            ChordHook::BassRival(_) => -f32::from(self.segment.bass.follows > 0),
            ChordHook::Propose(_) | ChordHook::Bass(_) | ChordHook::Rival(_) => return None,
        })
    }

    /// Runs a chord explainer on the segment as its hook was run, recording what it finds,
    /// and returns its unweighted evidence, or `None` for an explainer of the key layer.
    pub fn explain(&self, explainer: Explainer, params: &[f64], findings: &mut Vec<Finding>) -> Option<f32> {
        let (first, end) = self.span;
        Some(match explainer {
            Explainer::ChordSlice(f) => {
                (first..end).map(|i| f(&self.slice_context(i, first), params, findings)).sum()
            }
            Explainer::ChordClose(f) => {
                let (slices, next_slice, history) =
                    (&self.slices[first..end], self.slices.get(end), self.history);
                f(&ChordCloseContext { segment: self.segment, slices, next_slice, history }, params, findings)
            }
            _ => return None,
        })
    }

    /// Returns the segment's bass note as the bass rules decided it, as (slice index, note index, member),
    /// at the first slice of the segment where it sounds.
    pub fn bass_note(&self) -> Option<(usize, usize, usize)> {
        let (midi, tpc) = self.segment.bass.note?;
        let member = self.segment.chord.member_index(tpc)?;
        let (first, end) = self.span;
        (first..end).find_map(|i| {
            let index = self.slices[i].notes.iter().position(|n| n.midi == midi)?;
            Some((i, index, member))
        })
    }

    /// Returns a slice hook's unweighted evidence at each slice of the segment, or `None` for another hook.
    pub fn raw_by_slice(&self, hook: ChordHook, params: &[f64]) -> Option<Vec<f32>> {
        let ChordHook::Slice(f) = hook else { return None };
        let (first, end) = self.span;
        let context = |i: usize| self.slice_context(i, first);
        Some((first..end).map(|i| f(&context(i), params)).collect())
    }

    /// Returns what a slice hook received at slice `i`: the held bass counts from the slice after the opening.
    fn slice_context(&self, i: usize, first: usize) -> ChordSliceContext<'a> {
        let held_bass = if i == first { None } else { self.segment.held_bass };
        let chord = self.segment.chord;
        let heard_before = self.slices[first..i].iter().fold(0, |bits, s| bits | members_sounding(chord, s));
        ChordSliceContext::at(self.slices, i, chord, i == first).over(held_bass).after_hearing(heard_before)
    }

    fn slice_sum(&self, f: ChordSliceFn, params: &[f64]) -> f32 {
        let (first, end) = self.span;
        let context = |i: usize| self.slice_context(i, first);
        (first..end).map(|i| f(&context(i), params)).sum()
    }
}
