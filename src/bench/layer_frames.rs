//! The keys, chords and numerals offered at each frame one layer at a time,
//! as the beam stood a short time later.

use super::figure_offers::{Moment, add_figures};
use super::layer_offers::{LayerLimits, LayerOffers, layer_offers};
use super::offer_pool::OfferPool;
use super::runner::{BenchPiece, EvalConfig, lagged_slice, reading_at, slice_values_by_frame};
use crate::engine::model::KeyHypothesisId;
use crate::engine::search::Analysis;
use crate::score::slicing::Slice;
use crate::theory::label::Label;

/// Returns, for each frame,
/// the readings offered by layer from the beam a short time later (see `EvalConfig::offer_lag`),
/// ranked by the hypotheses' scores at that time.
pub fn layer_frames(
    analysis: &Analysis,
    piece: &BenchPiece,
    count: usize,
    config: &EvalConfig,
) -> Vec<LayerOffers> {
    let slices = &piece.slices;
    let per_slice: Vec<LayerOffers> =
        (0..slices.len()).map(|at| layer_offers_at(analysis, slices, at, config)).collect();
    slice_values_by_frame(slices, count, &per_slice)
}

/// Returns the keys, chords and numerals offered for slice `at` one layer at a time,
/// from the beam a short time later (see `EvalConfig::offer_lag`).
pub fn layer_offers_at(analysis: &Analysis, slices: &[Slice], at: usize, config: &EvalConfig) -> LayerOffers {
    let heard = lagged_slice(slices, at, config.offer_lag);
    let Some(pool) = OfferPool::after(analysis, heard) else {
        return LayerOffers::default();
    };
    let mut offers = layer_offers_from(analysis, &pool, at, config);
    add_figures(&mut offers, (analysis, &pool), &Moment { slices, at, heard }, config);
    offers
}

/// Returns the keys, chords and numerals of slice `at` that `pool` offers one layer at a time.
pub fn layer_offers_from(
    analysis: &Analysis,
    pool: &OfferPool,
    at: usize,
    config: &EvalConfig,
) -> LayerOffers {
    let (best, close) = candidates_from(analysis, pool, config);
    let score = |hypothesis: KeyHypothesisId| analysis.layers.score(hypothesis);
    layer_offers(&held_readings(analysis, close.into_iter(), at, score), best, &config.layer_limits())
}

/// Returns the best score of the beam a short time after slice `at`
/// and the hypotheses of that beam whose readings may be offered one layer at a time:
/// those within the largest layer margin of the best, best first.
pub fn layer_candidates(
    analysis: &Analysis,
    slices: &[Slice],
    at: usize,
    config: &EvalConfig,
) -> Option<(f32, Vec<KeyHypothesisId>)> {
    let pool = OfferPool::after(analysis, lagged_slice(slices, at, config.offer_lag))?;
    Some(candidates_from(analysis, &pool, config))
}

/// Returns the best score of `pool` and its hypotheses within the largest layer margin of the best.
fn candidates_from(
    analysis: &Analysis,
    pool: &OfferPool,
    config: &EvalConfig,
) -> (f32, Vec<KeyHypothesisId>) {
    let limits = config.layer_limits();
    let reach = limits.key_margin.max(limits.chord_margin).max(limits.numeral_margin);
    (pool.best, pool.within(analysis, reach).collect())
}

/// Returns each hypothesis's value with its label of slice `at`.
pub(super) fn held_readings(
    analysis: &Analysis,
    hypotheses: impl Iterator<Item = KeyHypothesisId>,
    at: usize,
    value: impl Fn(KeyHypothesisId) -> f32,
) -> Vec<(f32, Label)> {
    hypotheses.filter_map(|n| Some((value(n), reading_at(analysis, n, at)?))).collect()
}

impl EvalConfig {
    pub fn layer_limits(&self) -> LayerLimits {
        LayerLimits {
            count: self.offer_count,
            key_margin: self.key_offer_margin,
            chord_margin: self.chord_offer_margin,
            numeral_margin: self.numeral_offer_margin,
        }
    }
}
