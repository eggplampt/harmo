//! Round 63 trials: keys added to the keys offered by layer, beyond the limit on keys offered.

use super::layer_offers::LayerOffers;
use super::offer_pool::OfferPool;
use super::runner::EvalConfig;
use crate::heard::Heard;
use crate::theory::key::{Key, Mode};
use std::sync::OnceLock;

fn trial_bits() -> u32 {
    static BITS: OnceLock<u32> = OnceLock::new();
    *BITS.get_or_init(|| std::env::var("HARMO_R63").ok().and_then(|v| v.parse().ok()).unwrap_or(0))
}

fn trial_window() -> f64 {
    static W: OnceLock<f64> = OnceLock::new();
    *W.get_or_init(|| std::env::var("HARMO_R63_WINDOW").ok().and_then(|v| v.parse().ok()).unwrap_or(8.0))
}

/// Adds the trial keys to the keys offered at the moment.
pub fn add_keys(offers: &mut LayerOffers, (heard, pool): (&Heard, &OfferPool), config: &EvalConfig) {
    let bits = trial_bits();
    if bits == 0 {
        return;
    }
    let Some(&first) = pool.hypotheses.first() else { return };
    let Some(reading) = heard.reading_at(first, heard.now()) else { return };
    let mut push = |key: Key| {
        if !offers.keys.contains(&key) {
            offers.keys.push(key);
        }
    };
    if bits & 2 != 0 || (bits & 1 != 0 && mixes_modes(heard, reading.key)) {
        push(parallel(reading.key));
    }
    if bits & (4 | 32) != 0 {
        let moment = heard.slices()[heard.now()].start;
        let window = trial_window();
        let is_near = |start: f64, end: f64| end > moment - window && start < moment + window;
        let fits = |key: Key| bits & 32 == 0 || reading.chord().members().all(|tpc| key.is_scale_tone(tpc));
        for segment in heard.segments_of(first) {
            if is_near(segment.start, segment.end) && fits(segment.label.key) {
                push(segment.label.key);
            }
        }
    }
    if bits & 8 != 0
        && let Some(lag) = config.recall_lag
    {
        let earlier = heard.earlier(lag);
        if let Some(early_pool) = OfferPool::heard(&earlier) {
            let early = super::layer_frames::layer_offers_from(&earlier, &early_pool, config);
            for key in early.keys {
                push(key);
            }
        }
    }
    if bits & 16 != 0
        && let Some(lag) = config.recall_lag
    {
        let earlier = heard.earlier(lag);
        if let Some(early_pool) = OfferPool::heard(&earlier) {
            let same_chord =
                |l: &crate::theory::label::Label| l.root == reading.root && l.quality == reading.quality;
            let held = early_pool
                .within(&earlier, config.key_offer_margin)
                .filter_map(|n| earlier.reading_at(n, earlier.now()))
                .filter(|l| same_chord(l));
            for label in held {
                push(label.key);
            }
        }
    }
    if bits & (128 | 256 | 512) != 0
        && let Some(segment) = heard.segment_covering(first, heard.now())
        && let Some(memory) = heard.remembered(&segment)
        && let Some(before) = memory.held.before
        && (bits & 256 != 0 || memory.held.cadence.is_none())
        && (bits & 512 == 0 || tonic_triad_in(memory.held.key, before))
    {
        push(before);
    }
    if bits & 64 != 0
        && let Some(lag) = config.recall_lag
    {
        let earlier = heard.earlier(lag);
        if let Some(early_pool) = OfferPool::heard(&earlier)
            && let Some(&best) = early_pool.hypotheses.first()
            && let Some(label) = earlier.reading_at(best, earlier.now())
        {
            push(label.key);
        }
    }
}

/// Whether the tonic triad of `key` lies wholly in the natural scale of `other` (plus raised 6 and 7 in minor).
fn tonic_triad_in(key: Key, other: Key) -> bool {
    let third = if key.mode == Mode::Major { 4 } else { -3 };
    [key.tonic, key.tonic + third, key.tonic + 1].iter().all(|&tpc| other.is_scale_tone(tpc))
}

fn parallel(key: Key) -> Key {
    let mode = if key.mode == Mode::Major { Mode::Minor } else { Mode::Major };
    Key::new(key.tonic, mode)
}

/// Whether the notes heard from a bar before the moment to the last slice heard sound a degree that marks the
/// parallel mode: the lowered third or sixth of a major key, the raised third of a minor key.
fn mixes_modes(heard: &Heard, key: Key) -> bool {
    let marks: &[i32] = match key.mode {
        Mode::Major => &[key.tonic - 3, key.tonic - 4],
        Mode::Minor => &[key.tonic + 4],
    };
    let moment = heard.slices()[heard.now()].start;
    let window = trial_window();
    heard.slices()[..=heard.last()]
        .iter()
        .filter(|slice| slice.start + slice.duration > moment - window)
        .any(|slice| slice.notes.iter().any(|note| marks.contains(&note.tpc)))
}
