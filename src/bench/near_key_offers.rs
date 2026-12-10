//! Round 63: adds to the keys offered at a moment every key that the best-scoring hypothesis's own interpretation
//! holds within 8 quarter notes of the moment, before it or in the music heard since, up to the point at which the
//! offer is reported: the key the listener left before the moment, or the key they have since moved into, heard
//! as reached through the moment's chord. The interpretation then hears a change of key near the moment, and finding the point of modulation is "open to differing interpretations"
//! (Kostka, Payne and Almén 2023, p. 304): a chord near it may be heard in either key (pp. 302–303), so the key
//! left or the key reached may be written for the moment.

use super::layer_offers::LayerOffers;
use super::offer_pool::OfferPool;
use super::offer_related_keys::PIVOT_WINDOW;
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

/// Returns the keys of the best-scoring hypothesis's segments that lie within `PIVOT_WINDOW` of the moment, in the
/// order heard. The segments after the moment are those heard by the time the offer is reported, so a key reached
/// after the moment is one the listener has already heard the music move into.
pub fn keys_held_near(heard: &Heard, pool: &OfferPool) -> Vec<Key> {
    let Some(&first) = pool.hypotheses.first() else { return vec![] };
    let moment = heard.slices()[heard.now()].start;
    near_keys(&heard.segments_of(first), moment)
}

/// Returns the distinct keys of the segments that lie within `PIVOT_WINDOW` of the moment, in order.
pub fn near_keys(segments: &[SegmentReading], moment: f64) -> Vec<Key> {
    let is_near = |s: &&SegmentReading| s.end > moment - PIVOT_WINDOW && s.start < moment + PIVOT_WINDOW;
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
