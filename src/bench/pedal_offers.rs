//! Round 62: adds to the chords offered at a moment the leading chord in root position where its bass is a pedal
//! point. Kostka, Payne and Almén describe a pedal point as a tone that begins as a chord tone and stays while the
//! harmonies above it change, and advise leaving the inversions of the chords above it unmarked (2023, p. 210);
//! their example writes IV, without a figure, over a held tonic, which their ch. 9 writes as the pedal six-four IV64
//! (pp. 139–140). So an analyst may name the chord above a pedal in root position or by the pedal as its bass.

use super::layer_offers::{ChordName, LayerOffers};
use super::offer_pool::OfferPool;
use super::runner::EvalConfig;
use crate::engine::model::KeyHypothesisId;
use crate::heard::Heard;
use crate::pitch::pitch_class;

/// Adds to the chords offered at the moment, beyond the limit on chords offered, the chord of the best-scoring
/// hypothesis within the chord offer margin in root position, where that hypothesis hears its bass as a pedal.
pub fn add_pedal_roots(offers: &mut LayerOffers, (heard, pool): (&Heard, &OfferPool), config: &EvalConfig) {
    let Some(first) = pool.within(heard, config.chord_offer_margin).next() else {
        return;
    };
    let Some(chord) = pedal_root(heard, first) else {
        return;
    };
    if !offers.chords.contains(&chord) {
        offers.chords.push(chord);
    }
}

/// Returns the hypothesis's chord at the moment in root position, where its segment opened over a lowest note
/// held or struck again from the chord before, in which it was a chord member, that note is still the lowest
/// sounding at the moment, and it is not the chord's root.
pub fn pedal_root(heard: &Heard, hypothesis: KeyHypothesisId) -> Option<ChordName> {
    let segment = heard.segment_at(hypothesis, heard.now())?;
    let held = segment.heard.held_bass.filter(|held| held.began_as_chord_tone)?;
    let lowest = heard.slices()[heard.now()].bass()?;
    let chord = ChordName::of(&segment.label());
    let is_pedal = lowest.midi == held.midi && pitch_class(chord.root) != pitch_class(held.tpc);
    let mode: u32 = std::env::var("R62_PEDAL").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    let six_four = mode & 1 == 0 || chord.inversion == 2;
    (is_pedal && six_four && chord.inversion != 0).then_some(ChordName { inversion: 0, ..chord })
}
