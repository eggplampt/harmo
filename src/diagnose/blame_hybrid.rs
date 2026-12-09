//! Finds the hybrid of a stretch's two paths: the best hypothesis that reads the stretch as it was
//! read at the moment and the music after the near window as the reading ranked first at the end does, and the last
//! slice where the search held one.

use super::blame_paths::Keeper;
use super::blame_split::Blame;
use crate::engine::model::KeyHypothesisId;
use crate::theory::label::Label;
use serde::Serialize;
use std::collections::HashMap;

/// The gap between the first-ranked path and the hybrid where the hybrid was last held.
#[derive(Clone, Debug, Serialize)]
pub struct HybridGap {
    /// Whether a hybrid was held as long as the moment's path.
    pub held_to_loss: bool,
    /// From the stretch's end to the start of the slice after the hybrid was last held, in quarter notes.
    pub lost_after: f64,
    /// The first-ranked path's score minus the hybrid's there.
    pub gap: f32,
    pub blames: Vec<Blame>,
    /// At the next slice, what became of the hybrid's extension that reads that slice as the
    /// first-ranked reading does: `beam_width` or `chord_hypothesis_width` (pruned), or `not proposed`.
    pub next: &'static str,
    /// Where it was pruned, its rank among the hypotheses that competed for the beam (1 = best),
    /// and the first-ranked path's score minus its own.
    pub next_rank: Option<usize>,
    pub next_gap: Option<f32>,
}

/// Tells, with a cache, whether a hypothesis is a hybrid.
pub struct Hybrids<'a> {
    pub keeper: Keeper<'a>,
    /// The reading ranked first at the end of each slice.
    top: &'a [Option<Label>],
    /// The first slice after the near window.
    far: usize,
    agrees: HashMap<u32, bool>,
}

impl<'a> Hybrids<'a> {
    pub fn new(keeper: Keeper<'a>, top: &'a [Option<Label>], far: usize) -> Hybrids<'a> {
        Hybrids { keeper, top, far, agrees: HashMap::new() }
    }

    /// Returns the last slice from `from` up to `until` where the search held a hybrid, with the best one there.
    pub fn last_held(&mut self, from: usize, until: usize) -> Option<(usize, KeyHypothesisId)> {
        let mut held = None;
        for slice in from..=until {
            match self.best_at(slice) {
                Some(found) => held = Some((slice, found)),
                None => break,
            }
        }
        held
    }

    /// Finds, among the hypotheses pruned at `slice`, the best that extends a hybrid and reads the
    /// slice as the reading ranked first at the end does: its rank and score.
    pub fn pruned_at(&mut self, slice: usize) -> Option<(usize, f32, &'static str)> {
        let analysis = self.keeper.analysis;
        let dropped = analysis.pruned.get(slice)?;
        let extends =
            |hybrids: &mut Hybrids, parent| hybrids.keeper.keeps(parent) && hybrids.agrees(parent, slice - 1);
        let mut found = None;
        for pruned in dropped {
            if Some(pruned.segment.label()) == self.top[slice] && extends(self, pruned.parent) {
                found = Some((pruned.rank, pruned.score, pruned.cause.name()));
                break;
            }
        }
        found
    }

    /// Returns the best hybrid stored at a slice, in the beam or else beside it.
    pub fn best_at(&mut self, slice: usize) -> Option<KeyHypothesisId> {
        let key = &self.keeper.analysis.layers.key;
        let (beam, detail) = (key.ranking(slice)?, key.detail(slice)?);
        beam.iter().chain(detail.iter()).find(|&h| self.keeper.keeps(h) && self.agrees(h, slice))
    }

    /// Tells whether a hypothesis at `slice` reads every slice from `far` up to it as the reading ranked first at the end does.
    fn agrees(&mut self, hypothesis: KeyHypothesisId, slice: usize) -> bool {
        let layers = &self.keeper.analysis.layers;
        let mut unknown = Vec::new();
        let (mut current, mut at) = (hypothesis, slice);
        let mut found = loop {
            if at < self.far {
                break true;
            }
            if let Some(&known) = self.agrees.get(&current.0) {
                break known;
            }
            unknown.push((current, at));
            if Some(layers.segment(current).label()) != self.top[at] {
                break false;
            }
            current = layers.key.get(current).parent;
            if current == KeyHypothesisId::NONE || at == 0 {
                break at <= self.far;
            }
            at -= 1;
        };
        for (pending, at) in unknown.into_iter().rev() {
            found = found && Some(layers.segment(pending).label()) == self.top[at];
            self.agrees.insert(pending.0, found);
        }
        found
    }
}
