//! Round 63 trial: keys added to the keys offered by layer, beyond the limit on keys offered.

use super::layer_offers::LayerOffers;
use super::offer_pool::OfferPool;
use super::runner::EvalConfig;
use crate::heard::Heard;
use crate::theory::chord::Quality;
use crate::theory::key::{Key, Mode};
use std::sync::OnceLock;

fn trial_bits() -> u32 {
    static BITS: OnceLock<u32> = OnceLock::new();
    *BITS.get_or_init(|| std::env::var("HARMO_R63").ok().and_then(|v| v.parse().ok()).unwrap_or(0))
}

/// Adds the trial keys to the keys offered at the moment.
pub fn add_keys(offers: &mut LayerOffers, (heard, pool): (&Heard, &OfferPool), _config: &EvalConfig) {
    let bits = trial_bits();
    if bits == 0 {
        return;
    }
    let Some(&first) = pool.hypotheses.first() else { return };
    let Some(reading) = heard.reading_at(first, heard.now()) else { return };
    let mut push = |key| {
        if !offers.keys.contains(&key) {
            offers.keys.push(key);
        }
    };
    let own = match reading.quality {
        Quality::Major => Some(Key::new(reading.root, Mode::Major)),
        Quality::Minor => Some(Key::new(reading.root, Mode::Minor)),
        _ => None,
    };
    let Some(own) = own else { return };
    // 1: the first reading's major or minor triad as the tonic of its own key.
    // 2: only where it is the dominant of its key (a major triad on the fifth degree, not applied).
    // 4: only where it is diatonic and not the tonic.
    let degree = reading.key.degree_of(reading.root);
    let is_dominant = degree.number == 5 && degree.alteration == 0 && reading.tonicized.is_none();
    let is_diatonic_other = degree.number != 1 && reading.tonicized.is_none();
    if bits & 1 != 0 || (bits & 2 != 0 && is_dominant) || (bits & 4 != 0 && is_diatonic_other) {
        push(own);
    }
}
