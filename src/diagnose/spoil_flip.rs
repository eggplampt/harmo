//! Finds where the search's leading hypothesis first stops reading a slice as it was read at the
//! moment, and splits the score gap there between the new leader and the best hypothesis of the
//! same beam that still reads the slice that way.

use crate::bench::runner::reading_at;
use crate::engine::model::KeyHypothesisId;
use crate::engine::path::segments_of;
use crate::engine::ruleset::RuleSet;
use crate::engine::search::Analysis;
use crate::engine::trace::trace_segment;
use crate::score::slicing::Slice;
use crate::theory::label::Label;
use serde::Serialize;

/// The first slice after the moment whose leading hypothesis reads the slice otherwise.
#[derive(Clone, Debug, Serialize)]
pub struct Flip {
    /// From the start of the slice read to the start of the slice where the lead changed its reading.
    pub delay: f64,
    /// Whether the new leader extends the previous leader: the moment's segment grew and was renamed.
    pub grew: bool,
    /// Each rule's weighted score along the new leader minus that along the best hypothesis of the
    /// same beam keeping the moment's reading, over the segments they do not share that begin
    /// by the slice read, largest first; empty when no hypothesis keeps the moment's reading.
    pub evidence_then: Vec<(&'static str, f32)>,
    /// The same over the segments they do not share that begin after the slice read.
    pub evidence_since: Vec<(&'static str, f32)>,
}

/// The analysis and notes of one piece, with its rules.
pub struct Search<'a> {
    pub analysis: &'a Analysis,
    pub slices: &'a [Slice],
    pub rules: &'a RuleSet,
}

impl Search<'_> {
    /// Finds the first slice after `lagged` whose leader reads slice `at` otherwise than `moment`.
    pub fn flip(&self, at: usize, lagged: usize, moment: Option<Label>) -> Option<Flip> {
        let key = &self.analysis.layers.key;
        let leader = |slice: usize| key.ranking(slice).and_then(|r| r.first());
        let flipped = (lagged + 1..self.slices.len())
            .find(|&slice| leader(slice).is_some_and(|l| reading_at(self.analysis, l, at) != moment))?;
        let new = leader(flipped)?;
        let grew = leader(flipped - 1) == Some(self.analysis.layers.key.get(new).parent);
        let ranking = key.ranking(flipped)?;
        let keeper = ranking.iter().find(|&h| reading_at(self.analysis, h, at) == moment);
        let (evidence_then, evidence_since) = keeper.map(|k| self.evidence(new, k, at)).unwrap_or_default();
        Some(Flip {
            delay: self.slices[flipped].start - self.slices[at].start,
            grew,
            evidence_then,
            evidence_since,
        })
    }

    /// Splits each rule's difference between two hypotheses by whether the segment begins by `at`.
    fn evidence(&self, first: KeyHypothesisId, second: KeyHypothesisId, at: usize) -> (Evidence, Evidence) {
        let paths =
            [segments_of(self.analysis, self.slices, first), segments_of(self.analysis, self.slices, second)];
        let shared = paths[0].iter().zip(&paths[1]).take_while(|(a, b)| a.hypothesis == b.hypothesis).count();
        let (mut then, mut since): (Evidence, Evidence) = (Vec::new(), Vec::new());
        for (path, sign) in paths.iter().zip([1.0, -1.0]) {
            for (index, segment) in path.iter().enumerate().skip(shared) {
                let is_last = index + 1 == path.len();
                let side = if segment.slices.0 <= at { &mut then } else { &mut since };
                let traced = trace_segment(self.analysis, self.slices, self.rules, segment);
                for c in traced.iter().filter(|c| !(is_last && c.hook.ends_with("_close"))) {
                    add(side, c.rule, sign * c.weighted);
                }
            }
        }
        (tidy(then), tidy(since))
    }
}

type Evidence = Vec<(&'static str, f32)>;

fn add(evidence: &mut Evidence, rule: &'static str, amount: f32) {
    match evidence.iter_mut().find(|(r, _)| *r == rule) {
        Some(entry) => entry.1 += amount,
        None => evidence.push((rule, amount)),
    }
}

/// Drops the rules that do not differ and puts the largest differences first.
fn tidy(mut evidence: Evidence) -> Evidence {
    evidence.retain(|(_, amount)| amount.abs() >= 0.005);
    evidence.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
    evidence
}
