//! For the spoil probe: how the reading ranked first at the end relates to the hypothesis that led at the moment,
//! and which rules separate it from another hypothesis at the end.

use super::piece_context::PieceContext;
use crate::bench::runner::{EvalConfig, lagged_beam, lagged_slice, reading_at};
use crate::engine::model::KeyHypothesisId;
use crate::engine::path::segments_of;
use crate::engine::ruleset::RuleSet;
use crate::engine::search::Analysis;
use crate::engine::trace::trace_segment;
use crate::engine::trace_difference::trace_difference;
use std::collections::HashMap;

/// The pseudo-rule that stands for the charges of closing each hypothesis's last segment.
pub const CLOSE: &str = "(closing the last segment)";

pub type Evidence = Vec<(&'static str, f32)>;

pub struct Traces<'a> {
    pub context: &'a PieceContext<'a>,
    pub rules: &'a RuleSet,
    cache: HashMap<u32, Evidence>,
}

impl<'a> Traces<'a> {
    pub fn new(context: &'a PieceContext<'a>, rules: &'a RuleSet) -> Traces<'a> {
        Traces { context, rules, cache: HashMap::new() }
    }

    fn analysis(&self) -> &Analysis {
        &self.context.analysis
    }

    /// Returns the cause, whether the rival held the reading ranked first at the end, and the hypothesis ranked first at the end
    /// holding the moment's reading of slice `at`.
    pub fn cause(&self, at: usize, config: &EvalConfig) -> (&'static str, bool, Option<KeyHypothesisId>) {
        let (analysis, slices) = (self.analysis(), &self.context.piece.slices);
        let top = analysis.settled[0].0;
        let lagged = lagged_slice(slices, at, config.offer_lag);
        let best = lagged_beam(analysis, slices, at, config.offer_lag).and_then(|b| b.first());
        let ancestor = ancestor_at(analysis, top, lagged);
        let moment = best.and_then(|b| reading_at(analysis, b, at));
        let holder =
            analysis.settled.iter().map(|&(h, _)| h).find(|&h| reading_at(analysis, h, at) == moment);
        let leads_at_end = analysis.layers.key.ranking(slices.len() - 1).and_then(|r| r.first()) == Some(top);
        let rival_held = reading_at(analysis, ancestor, at) == reading_at(analysis, top, at);
        let cause = match (Some(ancestor) == best, leads_at_end) {
            (true, _) => "grew",
            (false, true) => "overtook",
            (false, false) => "final ranking",
        };
        (cause, rival_held && cause != "grew", holder)
    }

    /// Splits the final score gap between the reading ranked first at the end and `holder` by rule.
    pub fn evidence(&mut self, holder: KeyHypothesisId) -> Evidence {
        if let Some(found) = self.cache.get(&holder.0) {
            return found.clone();
        }
        let analysis = self.analysis();
        let (top, final_top) = analysis.settled[0];
        let final_holder = analysis.settled.iter().find(|(h, _)| *h == holder).map_or(final_top, |r| r.1);
        let slices = &self.context.piece.slices;
        let (differences, _) = trace_difference(analysis, slices, self.rules, (top, holder));
        let mut evidence: Evidence = differences.iter().map(|d| (d.rule, d.amount)).collect();
        let traced: f32 = evidence.iter().map(|e| e.1).sum();
        evidence.push((CLOSE, final_top - final_holder - traced));
        self.cache.insert(holder.0, evidence.clone());
        evidence
    }

    /// Splits the difference in closing charges between the reading ranked first at the end and `holder` by rule.
    pub fn closing(&self, holder: KeyHypothesisId) -> Evidence {
        let (analysis, slices) = (self.analysis(), &self.context.piece.slices);
        let mut closing: Evidence = Vec::new();
        for (hypothesis, sign) in [(analysis.settled[0].0, 1.0), (holder, -1.0)] {
            let Some(last) = segments_of(analysis, slices, hypothesis).pop() else { continue };
            let traced = trace_segment(analysis, slices, self.rules, &last);
            for c in traced.iter().filter(|c| c.hook.ends_with("_close")) {
                match closing.iter_mut().find(|(rule, _)| *rule == c.rule) {
                    Some(entry) => entry.1 += sign * c.weighted,
                    None => closing.push((c.rule, sign * c.weighted)),
                }
            }
        }
        closing.retain(|(_, amount)| amount.abs() >= 0.005);
        closing
    }
}

/// Returns the hypothesis that `last` extends at slice `slice`, following its parents back.
fn ancestor_at(analysis: &Analysis, last: KeyHypothesisId, slice: usize) -> KeyHypothesisId {
    let layers = &analysis.layers;
    let mut hypothesis = last;
    while layers.chord_hypothesis_of(hypothesis).reads as usize > slice {
        hypothesis = layers.key.get(hypothesis).parent;
    }
    hypothesis
}
