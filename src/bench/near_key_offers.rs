//! Round 63: adds to the keys offered at a moment every key that the best-scoring hypothesis's own interpretation
//! holds within 8 quarter notes before the moment. The interpretation then hears
//! a change of key near the moment, and finding the point of modulation is "open to differing interpretations"
//! (Kostka, Payne and Almén 2023, p. 304): a chord near it may be heard in either key (pp. 302–303), so the key
//! left or the key reached may be written for the moment.

use super::layer_offers::LayerOffers;
use super::offer_pool::OfferPool;
use super::offer_related_keys::is_held_before;
use crate::engine::path::SegmentReading;
use crate::heard::Heard;
use crate::theory::key::Key;

/// Adds to the keys offered at the moment, beyond the limit on keys offered, the keys that the best-scoring
/// hypothesis holds near the moment.
pub fn add_keys_held_near(offers: &mut LayerOffers, (heard, pool): (&Heard, &OfferPool)) {
    for key in keys_held_near(heard, pool) {
        if !offers.keys.contains(&key) {
            offers.keys.push(key);
        }
    }
}

/// Returns the keys of the best-scoring hypothesis's segments that lie within `PIVOT_WINDOW` before the moment or
/// cover it, in the order heard.
pub fn keys_held_near(heard: &Heard, pool: &OfferPool) -> Vec<Key> {
    let Some(&first) = pool.hypotheses.first() else { return vec![] };
    let moment = heard.slices()[heard.now()].start;
    near_keys(&heard.segments_of(first), moment)
}

/// Returns the distinct keys of the segments that lie within `PIVOT_WINDOW` before the moment or cover it, in order.
/// A segment that begins after the moment holds a key of music that has yet to sound at the moment.
pub fn near_keys(segments: &[SegmentReading], moment: f64) -> Vec<Key> {
    let is_near = |s: &&SegmentReading| is_held_before(s.start..s.end, moment);
    let mut keys: Vec<Key> = Vec::new();
    for segment in segments.iter().filter(is_near) {
        if !keys.contains(&segment.label.key) {
            keys.push(segment.label.key);
        }
    }
    keys
}

#[cfg(test)]
#[path = "near_key_offers_tests.rs"]
mod tests;
