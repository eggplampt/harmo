//! Follows, after a stretch, the best hypothesis that still reads the stretch as it was read at the
//! moment (the moment's path) until it leaves the search, and finds the first-ranked reading's ancestor there
//! (the first-ranked path) and where the two parted.

use crate::bench::runner::reading_at;
use crate::engine::model::KeyHypothesisId;
use crate::engine::search::Analysis;
use crate::theory::label::Label;
use std::collections::HashMap;

/// How the moment's path was lost.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Loss {
    /// No hypothesis of the beam reads the stretch so at the slice after `last`, and none extends one that did.
    Pruned,
    /// No hypothesis reads the stretch so at the slice after `last`, but one extends a hypothesis
    /// that did: its segment over the stretch grew and was renamed.
    Renamed,
    /// Hypotheses reading the stretch so lasted to the end; the ranking at the end put the first-ranked path first.
    FinalRanking,
    /// No hypothesis at the end reads the stretch so, though the beam at the last slice held one.
    Closing,
}

/// The two paths at the last slice where the moment's path was in the search.
pub struct Paths {
    pub loss: Loss,
    /// The last slice where a hypothesis kept the moment's reading.
    pub last: usize,
    pub moment: KeyHypothesisId,
    pub top: KeyHypothesisId,
    /// The slice of their last common ancestor, if they have one.
    pub common: Option<usize>,
    /// The two hypotheses' places in the beam at `last` (0 = first), if they are in it.
    pub ranks: (Option<usize>, Option<usize>),
}

/// Tells, with a cache, whether a hypothesis reads every slice of a stretch with one label.
pub struct Keeper<'a> {
    pub analysis: &'a Analysis,
    slices: (usize, usize),
    label: Label,
    cache: HashMap<u32, bool>,
}

impl<'a> Keeper<'a> {
    pub fn new(analysis: &'a Analysis, slices: (usize, usize), label: Label) -> Keeper<'a> {
        Keeper { analysis, slices, label, cache: HashMap::new() }
    }

    pub fn keeps(&mut self, hypothesis: KeyHypothesisId) -> bool {
        let layers = &self.analysis.layers;
        let parent = layers.key.get(hypothesis).parent;
        let opened_after = layers.segment(hypothesis).heard.start as usize > self.slices.1;
        if opened_after && let Some(&found) = self.cache.get(&parent.0) {
            self.cache.insert(hypothesis.0, found);
            return found;
        }
        let (first, last) = self.slices;
        let found = (first..=last).all(|at| reading_at(self.analysis, hypothesis, at) == Some(self.label));
        self.cache.insert(hypothesis.0, found);
        found
    }

    /// Tells whether a hypothesis stored at a slice extends one that keeps the label.
    fn extends_one(&mut self, slice: usize) -> bool {
        let key = &self.analysis.layers.key;
        let (Some(beam), Some(detail)) = (key.ranking(slice), key.detail(slice)) else { return false };
        beam.iter().chain(detail.iter()).any(|h| self.keeps(key.get(h).parent))
    }

    /// Returns the best hypothesis stored at a slice, in the beam or else beside it, that keeps the label.
    fn best_at(&mut self, slice: usize) -> Option<KeyHypothesisId> {
        let key = &self.analysis.layers.key;
        let (beam, detail) = (key.ranking(slice)?, key.detail(slice)?);
        beam.iter().chain(detail.iter()).find(|&h| self.keeps(h))
    }
}

/// Follows the moment's path from slice `from`, or returns `None` if no hypothesis there keeps it.
pub fn follow(keeper: &mut Keeper, from: usize, slice_count: usize) -> Option<Paths> {
    let analysis = keeper.analysis;
    let mut best = keeper.best_at(from)?;
    let mut last = from;
    for slice in from + 1..slice_count {
        match keeper.best_at(slice) {
            Some(found) => (best, last) = (found, slice),
            None => {
                let loss = if keeper.extends_one(slice) { Loss::Renamed } else { Loss::Pruned };
                return Some(paths(analysis, loss, last, best));
            }
        }
    }
    let ranked = analysis.settled.iter().map(|&(h, _)| h).find(|&h| keeper.keeps(h));
    let loss = if ranked.is_some() { Loss::FinalRanking } else { Loss::Closing };
    Some(paths(analysis, loss, last, ranked.unwrap_or(best)))
}

fn paths(analysis: &Analysis, loss: Loss, last: usize, moment: KeyHypothesisId) -> Paths {
    let top = ancestor_at(analysis, analysis.settled[0].0, last);
    let beam = analysis.layers.key.ranking(last);
    let rank = |h: KeyHypothesisId| beam.as_ref().and_then(|b| b.position(h));
    let common = common_ancestor(analysis, moment, top).map(|h| slice_of(analysis, h));
    Paths { loss, last, moment, top, common, ranks: (rank(moment), rank(top)) }
}

fn slice_of(analysis: &Analysis, hypothesis: KeyHypothesisId) -> usize {
    analysis.layers.chord_hypothesis_of(hypothesis).reads as usize
}

/// Returns the hypothesis that `last` extends at slice `slice`, following its parents back.
pub fn ancestor_at(analysis: &Analysis, last: KeyHypothesisId, slice: usize) -> KeyHypothesisId {
    let mut hypothesis = last;
    while slice_of(analysis, hypothesis) > slice {
        hypothesis = analysis.layers.key.get(hypothesis).parent;
    }
    hypothesis
}

/// Returns the latest hypothesis that both extend, walking back from the same slice.
fn common_ancestor(
    analysis: &Analysis,
    first: KeyHypothesisId,
    second: KeyHypothesisId,
) -> Option<KeyHypothesisId> {
    let (mut a, mut b) = (first, second);
    while a != b {
        if a == KeyHypothesisId::NONE || b == KeyHypothesisId::NONE {
            return None;
        }
        let (slice_a, slice_b) = (slice_of(analysis, a), slice_of(analysis, b));
        if slice_a >= slice_b {
            a = analysis.layers.key.get(a).parent;
        }
        if slice_b >= slice_a {
            b = analysis.layers.key.get(b).parent;
        }
    }
    (a != KeyHypothesisId::NONE).then_some(a)
}
