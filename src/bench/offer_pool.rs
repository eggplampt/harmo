//! The hypotheses from which readings are offered for a moment.

use crate::engine::model::{Function, KeyHypothesisId};
use crate::engine::ranking::Ranking;
use crate::engine::search::Analysis;

/// The hypotheses from which readings are offered: a beam, best first,
/// with the hypotheses held beside it at another level of detail merged in by score.
/// Gaps are measured from the beam's best hypothesis, so a reading held at another level of detail
/// that scores above it does not push the beam's alternatives out of the margin.
pub struct OfferPool {
    /// The score of the beam's best hypothesis.
    pub best: f32,
    /// The hypotheses, best first; ties keep the beam's first.
    pub hypotheses: Vec<KeyHypothesisId>,
}

impl OfferPool {
    /// Returns the pool of the beam alone, or `None` if the beam is empty.
    pub fn of_beam(analysis: &Analysis, beam: Ranking<Function>) -> Option<OfferPool> {
        let best = analysis.layers.score(beam.first()?);
        Some(OfferPool { best, hypotheses: beam.iter().collect() })
    }

    /// Returns the pool of the beam after slice `heard` and the hypotheses held beside it,
    /// or `None` if that beam is empty or not stored.
    pub fn after(analysis: &Analysis, heard: usize) -> Option<OfferPool> {
        let mut pool = OfferPool::of_beam(analysis, analysis.layers.key.ranking(heard)?)?;
        let detail = analysis.layers.key.detail(heard).unwrap_or(Ranking::EMPTY);
        if !detail.is_empty() {
            let score = |hypothesis: &KeyHypothesisId| analysis.layers.score(*hypothesis);
            pool.hypotheses.extend(detail.iter());
            pool.hypotheses.sort_by(|a, b| score(b).total_cmp(&score(a)));
        }
        Some(pool)
    }

    /// Returns each hypothesis whose score falls no more than `margin` below the beam's best, best first.
    pub fn within<'a>(
        &'a self,
        analysis: &'a Analysis,
        margin: f32,
    ) -> impl Iterator<Item = KeyHypothesisId> + 'a {
        let is_close =
            move |hypothesis: &KeyHypothesisId| self.best - analysis.layers.score(*hypothesis) <= margin;
        self.hypotheses.iter().copied().filter(is_close)
    }
}
