//! What is offered at each slice of a piece, read one moment at a time so that the readers of a moment share the
//! pools the readings are offered from (`OfferPool::for_offers`), each built once.

use crate::layer::judged::{LayerKey, layer_readings_of};
use crate::runner::EvalConfig;
use harmo::engine::search::Analysis;
use harmo::heard::Heard;
use harmo::offers::key_status::{KeyStatus, key_status_with};
use harmo::offers::layer::LayerOffers;
use harmo::offers::layer::heard::{layer_offers_heard, layer_offers_of_whole};
use harmo::offers::offered::holders::{offered_at, offered_readings_at};
use harmo::score::slicing::Slice;
use harmo::theory::label::Label;

/// What is offered at each slice, one entry for each slice.
#[derive(Default)]
pub struct SliceOffers {
    /// The readings offered at the time.
    pub offered: Vec<Vec<Label>>,
    /// The readings offered once settled.
    pub offered_settled: Vec<Vec<Label>>,
    /// For each reading offered once settled, the place of the reading it is an option of (`offered_readings_at`).
    pub offered_settled_places: Vec<Vec<usize>>,
    /// The keys, chords and numerals offered one layer at a time once settled.
    pub layers: Vec<LayerOffers>,
    /// The reading that stands for each key and each chord offered by layer once settled.
    pub layer_readings: Vec<(Vec<LayerKey>, Vec<Label>)>,
    /// Whether the key is open or settled at the time.
    pub key_status: Vec<Option<KeyStatus>>,
}

impl SliceOffers {
    /// Reads what is offered at each slice at the time, by `config`, and once settled, by `settled`.
    pub fn read(
        analysis: &Analysis,
        slices: &[Slice],
        (config, settled): (&EvalConfig, &EvalConfig),
    ) -> SliceOffers {
        let mut offers = SliceOffers::default();
        for at in 0..slices.len() {
            offers.offered.push(offered_at(analysis, slices, at, &config.offers));
            offers.key_status.push(key_status_with(
                &Heard::at(analysis, slices, at, config.offers.offer_lag),
                &config.offers,
            ));
            let (labels, places): (Vec<Label>, Vec<usize>) =
                offered_readings_at(analysis, slices, at, &settled.offers).into_iter().unzip();
            let heard_settled = Heard::at(analysis, slices, at, settled.offers.offer_lag);
            let layers = match settled.offers.offers_by_states(&heard_settled) {
                true => layer_offers_of_whole(&labels),
                false => layer_offers_heard(&heard_settled, &settled.offers),
            };
            offers.layer_readings.push(layer_readings_of(&heard_settled, settled, (&labels, &layers)));
            offers.layers.push(layers);
            offers.offered_settled.push(labels);
            offers.offered_settled_places.push(places);
        }
        offers
    }

    /// Reads only the readings offered at each slice once settled, by `settled`, with their places, leaving the
    /// rest empty.
    pub fn read_settled(analysis: &Analysis, slices: &[Slice], settled: &EvalConfig) -> SliceOffers {
        let (offered_settled, offered_settled_places) = (0..slices.len())
            .map(|at| offered_readings_at(analysis, slices, at, &settled.offers).into_iter().unzip())
            .unzip();
        SliceOffers { offered_settled, offered_settled_places, ..SliceOffers::default() }
    }
}
