//! The keys, chords and numerals offered at each frame one layer at a time,
//! as the beam stood a short time later.

use super::arpeggio_offers::add_arpeggio;
use super::figure_offers::add_figures;
use super::layer_offers::{ChordName, LayerLimits, LayerOffers, layer_offers};
use super::moment_bass_offers::add_moment_bass;
use super::offer_pool::OfferPool;
use super::parallel_key_offers::add_parallel_key;
use super::rootless_offers::add_rootless;
use super::runner::{BenchPiece, EvalConfig, offered_from, reading_at, slice_values_by_frame};
use super::sixth_offers::add_sixth;
use super::tonicized_key_offers::add_tonicized_key;
use super::triad_offers::add_triad;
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
    add_rootless(&mut offers, (heard, &pool), config);
    add_triad(&mut offers, (heard, &pool), config);
    add_arpeggio(&mut offers, (heard, &pool), config);
    add_moment_bass(&mut offers, (heard, &pool), config);
    add_sixth(&mut offers, (heard, &pool), config);
    add_parallel_key(&mut offers, (heard, &pool));
    add_tonicized_key(&mut offers, (heard, &pool));
    add_whole_readings(&mut offers, &offered_from(heard, &pool, config));
    offers
}

/// Adds to the offers by layer the key, the chord and the numeral of each reading offered whole,
/// beyond the limit on each layer's count, so that what is offered whole is offered by layer too.
fn add_whole_readings(offers: &mut LayerOffers, whole: &[Label]) {
    for label in whole {
        if !offers.keys.contains(&label.key) {
            offers.keys.push(label.key);
        }
        let chord = ChordName::of(label);
        if !offers.chords.contains(&chord) {
            offers.chords.push(chord);
        }
        if !offers.numerals.contains(label) {
            offers.numerals.push(*label);
        }
    }
}

/// Returns the keys, chords and numerals of the slice heard now that `pool` offers one layer at a time.
pub fn layer_offers_from(heard: &Heard, pool: &OfferPool, config: &EvalConfig) -> LayerOffers {
    let (best, close) = candidates_from(heard, pool, config);
    let readings =
        close.into_iter().filter_map(|n| Some((pool.score(heard, n), heard.reading_at(n, heard.now())?)));
    layer_offers(&readings.collect::<Vec<_>>(), best, &config.layer_limits())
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
