//! Rebuilds the choice that ended the hybrid of a stretch's two paths. A new segment opens only after
//! the hypothesis that leads into it best, so where the first-ranked path opens the segment the hybrid
//! would need, the hybrid's lead-in lost to the first-ranked path's. This compares the first-ranked path with the
//! hypothetical hybrid that opens the same segment after the best hybrid of the slice before.

use super::blame_hybrid::Hybrids;
use super::blame_paths::ancestor_at;
use super::blame_split::{Blame, Split};
use crate::engine::hypothesis::Hypothesis;
use crate::engine::layers::Layers;
use crate::engine::search::Analysis;
use crate::score::slicing::Slice;
use serde::Serialize;

/// The choice of history for the segment where the hybrid was lost.
#[derive(Clone, Debug, Serialize)]
pub struct MergeGap {
    /// From the stretch's end to the start of that segment, in quarter notes.
    pub after: f64,
    /// The first-ranked path's score there minus the hypothetical hybrid's, both with the segment just opened.
    pub gap: f32,
    pub blames: Vec<Blame>,
}

/// What the comparison needs: the analysis, a copy of its layers to add the hybrid to, and the stretch.
pub struct Merge<'a> {
    pub analysis: &'a Analysis,
    pub scratch: &'a mut Layers,
    pub slices: &'a [Slice],
    pub split: (&'a crate::engine::ruleset::RuleSet, (usize, usize)),
}

impl Merge<'_> {
    /// Compares the histories at the first-ranked path's segment that covers slice `lost`, where the hybrid was lost;
    /// `None` where that segment began by the stretch's end or no hybrid led into it.
    pub fn compare(&mut self, hybrids: &mut Hybrids, lost: usize) -> Option<MergeGap> {
        let (analysis, (rules, stretch)) = (self.analysis, self.split);
        let top = ancestor_at(analysis, analysis.settled[0].0, lost);
        let opening = analysis.layers.segment(top).heard.start as usize;
        if opening <= stretch.1 {
            return None;
        }
        let opened = ancestor_at(analysis, top, opening);
        let lead = hybrids.best_at(opening - 1)?;
        let (chords, keys) = (self.scratch.chord.len(), self.scratch.key.len());
        let chord = analysis.layers.chord.get(analysis.layers.key.get(opened).reads);
        let lead_chord = analysis.layers.key.get(lead).reads;
        let chord = Hypothesis { parent: lead_chord, previous: lead_chord, score: 0.0, ..*chord };
        let reads = self.scratch.chord.push(chord);
        let key = Hypothesis { parent: lead, previous: lead, reads, ..*analysis.layers.key.get(opened) };
        let hybrid = self.scratch.key.push(key);
        let split = Split { layers: self.scratch, slices: self.slices, rules, stretch };
        let blames = split.split((opened, hybrid), false);
        self.scratch.chord.hypotheses.truncate(chords);
        self.scratch.key.hypotheses.truncate(keys);
        let end = &self.slices[stretch.1];
        let after = self.slices[opening].start - (end.start + end.duration);
        Some(MergeGap { after, gap: blames.iter().map(|b| b.amount).sum(), blames })
    }
}
