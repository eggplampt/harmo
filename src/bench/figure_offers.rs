//! Round 30: adds to the chords offered at a moment the figure heard at the beat
//! inside the leading harmony, as a rival chord that takes no place in the beam.
//! A figure is the chord member in the bass and whether the seventh sounds;
//! the harmony (key, root and triad) is that of a hypothesis the offers are drawn from.

use super::beat_figure::figure_between;
use super::layer_offers::{ChordName, LayerOffers};
use super::offer_pool::OfferPool;
use super::runner::EvalConfig;
use crate::engine::model::KeyHypothesisId;
use crate::heard::Heard;

/// The metric level from which a slice's onset counts as a beat.
const BEAT_LEVEL: u8 = 2;

/// Adds to the chords offered at the moment the figure heard at the beat inside the harmony of the
/// best-scoring hypothesis within the chord offer margin, beyond the limit on chords offered.
pub fn add_figures(offers: &mut LayerOffers, (heard, pool): (&Heard, &OfferPool), config: &EvalConfig) {
    let mut hypotheses = pool.within(heard, config.chord_offer_margin);
    let Some(chord) = hypotheses.find_map(|hypothesis| beat_figure(heard, hypothesis)) else {
        return;
    };
    if !offers.chords.contains(&chord) {
        offers.chords.push(chord);
    }
}

/// Returns the figure heard at the beat of the slice heard now inside the hypothesis's harmony,
/// if it has a segment then.
pub fn beat_figure(heard: &Heard, hypothesis: KeyHypothesisId) -> Option<ChordName> {
    let segment = heard.segment_at(hypothesis, heard.now())?;
    let window = beat_window(heard, segment.heard.start as usize);
    Some(ChordName::of(&figure_between(heard.slices(), segment.label(), window)))
}

/// Returns the span in which the beat's figure is read: from the beat's onset, or the segment's start
/// if later, to the next beat, cut at two quarter notes after the onset and at the end of the music heard when the
/// offer is reported. The figure is the one heard over the beat, looking back from that point.
fn beat_window(heard: &Heard, segment_start: usize) -> (f64, f64) {
    let (slices, now, last) = (heard.slices(), heard.now(), heard.last());
    let onset =
        (segment_start..=now).rev().find(|&i| slices[i].metric_level >= BEAT_LEVEL).unwrap_or(segment_start);
    let next_beat = (now + 1..slices.len()).find(|&i| slices[i].metric_level >= BEAT_LEVEL);
    let heard_end = slices[last].start + slices[last].duration;
    let end = next_beat.map_or(heard_end, |i| slices[i].start).min(heard_end);
    (slices[onset].start, end.min(slices[onset].start + 2.0))
}
