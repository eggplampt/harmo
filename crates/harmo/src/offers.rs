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
pub mod moment_bass_offers;
pub mod offer;
pub mod offered;
pub mod parallel_key_offers;
pub mod rootless_offers;
pub mod sixth_offers;
pub mod tonicized_key_offers;
pub mod triad_offers;
