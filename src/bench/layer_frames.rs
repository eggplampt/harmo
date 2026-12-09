//! The keys, chords and numerals offered at each frame one layer at a time,
//! as the beam stood a short time later.

use super::figure_offers::add_figures;
use super::layer_offers::{LayerLimits, LayerOffers, layer_offers};
use super::offer_pool::OfferPool;
use super::offer_related_keys::RelatedKeyOffers;
use super::runner::{BenchPiece, EvalConfig, reading_at, slice_values_by_frame};
use crate::engine::model::KeyHypothesisId;
use crate::engine::search::Analysis;
use crate::heard::Heard;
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
    layer_offers_heard(&Heard::at(analysis, slices, at, config.offer_lag), config)
}

/// Returns the keys, chords and numerals of the slice heard now offered one layer at a time
/// from the latest beam heard.
pub fn layer_offers_heard(heard: &Heard, config: &EvalConfig) -> LayerOffers {
    let Some(pool) = OfferPool::heard(heard) else {
        return LayerOffers::default();
    };
    let mut offers = layer_offers_from(heard, &pool, config);
    add_figures(&mut offers, (heard, &pool), config);
    offers
}

/// Returns the keys, chords and numerals of the slice heard now that `pool` offers one layer at a time.
pub fn layer_offers_from(heard: &Heard, pool: &OfferPool, config: &EvalConfig) -> LayerOffers {
    let (best, close) = candidates_from(heard, pool, config);
    let readings =
        close.into_iter().filter_map(|n| Some((heard.score(n), heard.reading_at(n, heard.now())?)));
    let mut offers = layer_offers(&readings.collect::<Vec<_>>(), best, &config.layer_limits());
    if config.related_key_layer > 0 {
        add_related_keys(&mut offers, heard, pool, config);
    }
    offers
}

/// Adds the keys of readings of the first reading's chord in a closely related key, beyond the key margin,
/// as the trial form `related_key_layer` says.
fn add_related_keys(offers: &mut LayerOffers, heard: &Heard, pool: &OfferPool, config: &EvalConfig) {
    let form = config.related_key_layer;
    let reading = |n: KeyHypothesisId| heard.reading_at(n, heard.now());
    let Some(first) = pool.hypotheses.first().and_then(|&n| reading(n)) else { return };
    if form == 3 && offers.keys.len() != 1 {
        return;
    }
    let count = if form == 3 { 2 } else { config.offer_count };
    for &n in &pool.hypotheses {
        if offers.keys.len() >= count {
            break;
        }
        let Some(label) = reading(n) else { continue };
        let gap = pool.best - heard.score(n);
        if !RelatedKeyOffers::Close.admits(&label, &first, gap) || offers.keys.contains(&label.key) {
            continue;
        }
        offers.keys.push(label.key);
        if form == 2 && offers.numerals.len() < config.offer_count && !offers.numerals.contains(&label) {
            offers.numerals.push(label);
        }
    }
}

/// Returns the best score of the latest beam heard and the hypotheses of that beam whose readings may be
/// offered one layer at a time: those within the largest layer margin of the best, best first.
pub fn layer_candidates(heard: &Heard, config: &EvalConfig) -> Option<(f32, Vec<KeyHypothesisId>)> {
    let pool = OfferPool::heard(heard)?;
    Some(candidates_from(heard, &pool, config))
}

/// Returns the best score of `pool` and its hypotheses within the largest layer margin of the best.
fn candidates_from(heard: &Heard, pool: &OfferPool, config: &EvalConfig) -> (f32, Vec<KeyHypothesisId>) {
    let limits = config.layer_limits();
    let reach = limits.key_margin.max(limits.chord_margin).max(limits.numeral_margin);
    (pool.best, pool.within(heard, reach).collect())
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
