//! What the analysis offers at each moment: the readings a listener might hold, chosen from the beam.
//!
//! The analysis document, the viewer and the benchmark all read the readings offered from here.

pub mod arpeggio_offers;
pub mod beat_figure;
pub mod committed_key;
pub mod config;
pub mod figure_offers;
pub mod interpretive_spans;
pub mod key_status;
pub mod label_relation;
pub mod layer_offers;
pub mod layer_offers_heard;
pub mod offer_beat_figure;
pub mod offer_filter;
pub mod offer_pool;
pub mod offer_recalled_chord;
pub mod offer_recalled_key;
pub mod offer_related_keys;
pub mod offer_remembered_bass;
pub mod offer_tonic_arrival;
pub mod offered_closure;
pub mod offered_holders;
pub mod parallel_key_offers;
pub mod rootless_offers;
pub mod tonicized_key_offers;
pub mod triad_offers;
