//! The settings of the search and of what it offers at each moment.

use super::layer_offers::LayerLimits;
use super::offer::filter::OfferFilter;
use super::offer::related_keys::RelatedKeyOffers;
use crate::engine::search::Config;

#[derive(Clone, Debug)]
pub struct OfferConfig {
    pub engine: Config,
    /// At most this many distinct readings are offered...
    pub offer_count: usize,
    /// ...taken from the hypotheses within this score margin of the best.
    pub offer_margin: f32,
    /// Readings are offered as the beam stood this many quarter notes after the moment in question,
    /// modeling a listener who has heard a little further.
    pub offer_lag: f64,
    /// The readings offered are judged, for the figures that decide whether a change is kept,
    /// as the beam stood this many quarter notes after the moment: once they have settled.
    pub settled_lag: f64,
    /// When keys are offered on their own (see `layer_offers`), the most a key's shortfall may be.
    pub key_offer_margin: f32,
    /// When chords are offered on their own, the most a chord's shortfall may be.
    pub chord_offer_margin: f32,
    /// When numerals are built from the keys and chords offered,
    /// the most their combined shortfall may be.
    pub numeral_offer_margin: f32,
    /// A span is marked open to interpretation when the joint list offered for its first slice,
    /// taken within this margin instead of the offer margin, holds another reading.
    pub interpretive_margin: f32,
    /// Which alternatives are left out of the joint list (see `offer::filter`).
    pub offer_filter: OfferFilter,
    /// Which readings in a closely related key are offered beyond the offer margin (see `offer::related_keys`).
    pub related_key_offers: RelatedKeyOffers,
    /// Where readings are offered once settled, the delay after the moment at which they were first offered,
    /// whose readings of the first reading's chord in another key, or of its harmony at another level of detail,
    /// are recalled (see `offer::recalled::key` and `offer::recalled::chord`).
    pub recall_lag: Option<f64>,
    /// Which offer rules add readings beyond the offer margin, one bit each, in the order of `OFFER_RULES`.
    pub offer_rules: u16,
    /// Where set, the most hearings merged away at a new chord that are offered, at the end of the list, after
    /// the readings held in the beam or beside it and those the offer rules add; where unset, they are ranked
    /// among the held readings by their standing.
    pub merged_offers: Option<usize>,
}

/// The bit of `OfferConfig::offer_rules` that switches the change of key placed at another chord.
pub const PIVOT_RULE: u8 = 2;

/// The offer rules that `OfferConfig::offer_rules` switches, by bit.
pub const OFFER_RULES: [&str; 9] = [
    "related key",
    "figure at the beat",
    "key held near",
    "key at the time",
    "chord at the time",
    "bass struck",
    "root remembered",
    "tonic arrival",
    "bass at the moment",
];

/// The default delay, in quarter notes, at which the readings offered are judged once settled: two bars of 4/4.
pub const SETTLED_LAG: f64 = 8.0;

impl OfferConfig {
    /// Returns the configuration that offers readings as they stand once settled, `settled_lag` quarter notes
    /// after the moment, recalling those offered `offer_lag` quarter notes after it.
    pub fn settled(&self) -> OfferConfig {
        OfferConfig { offer_lag: self.settled_lag, recall_lag: Some(self.offer_lag), ..self.clone() }
    }

    pub fn layer_limits(&self) -> LayerLimits {
        LayerLimits {
            count: self.offer_count,
            key_margin: self.key_offer_margin,
            chord_margin: self.chord_offer_margin,
            numeral_margin: self.numeral_offer_margin,
        }
    }
}

impl Default for OfferConfig {
    fn default() -> OfferConfig {
        OfferConfig {
            engine: Config::default(),
            // The margins were chosen from the calibration on `tune`, as docs/search.md's Settings records:
            // the offer margins at a match rate of 2%, the interpretive margin at 5%.
            // The chord margin was then narrowed from 2.5 to 2.0 to hold the mean number of chords offered
            // when the figure heard at the beat joined them.
            offer_count: 4,
            offer_margin: 1.75,
            offer_lag: 2.0,
            settled_lag: SETTLED_LAG,
            key_offer_margin: 2.5,
            chord_offer_margin: 2.0,
            numeral_offer_margin: 1.75,
            interpretive_margin: 1.0,
            offer_filter: OfferFilter::UnheardRootOrSeventhInPlace,
            related_key_offers: RelatedKeyOffers::Tonicization,
            recall_lag: None,
            offer_rules: 0x1ff,
            merged_offers: Some(1),
        }
    }
}
