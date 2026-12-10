//! Round 63: adds to the keys offered at a moment the parallel key of the first key offered, where the notes heard
//! around the moment, by the time the offer is reported, sound a degree of the parallel mode that the key's own
//! scale lacks. Moving between parallel keys
//! is not a modulation but a change of mode, or mode mixture (Kostka, Payne and Almén 2023, p. 300): the tonic stays,
//! so a passage that borrows from the parallel mode may be written as borrowed chords in the key or in the parallel
//! key, and the minor tonic itself appears "more often in longer passages in the parallel minor" (p. 362).

use super::layer_offers::LayerOffers;
use super::offer_pool::OfferPool;
use crate::heard::Heard;
use crate::pitch::Tpc;
use crate::score::slicing::Slice;
use crate::theory::key::{Key, Mode};

/// How far before the moment, in quarter notes, a degree of the parallel mode counts as heard near it: the window
/// within which the verdicts count a change of key placed at another chord as the same change. Round 63 measured
/// 4, 16 and 32 (both experts' keys offered on agreement-tune +7.26, +10.27 and +13.15 points against +8.21 at 8):
/// the gain per key added falls as the window grows, and so does the share of the keys added that are an expert's.
const MIXTURE_WINDOW: f64 = 8.0;

/// Adds to the keys offered at the moment, beyond the limit on keys offered, the parallel key of the key of the
/// best-scoring hypothesis, where the parallel mode is heard around the moment.
pub fn add_parallel_key(offers: &mut LayerOffers, (heard, pool): (&Heard, &OfferPool)) {
    let Some(key) = parallel_key(heard, pool) else { return };
    if !offers.keys.contains(&key) {
        offers.keys.push(key);
    }
}

/// Returns the parallel key of the best-scoring hypothesis's key at the moment, where the music from
/// `MIXTURE_WINDOW` before the moment to the end of the music heard when the offer is reported sounds a degree that
/// marks the parallel mode. A listener who has heard the passage around the moment in the other mode may hear the
/// moment in the parallel key, looking back from that point.
pub fn parallel_key(heard: &Heard, pool: &OfferPool) -> Option<Key> {
    let first = *pool.hypotheses.first()?;
    let key = heard.reading_at(first, heard.now())?.key;
    let moment = heard.slices()[heard.now()].start;
    let near =
        heard.slices()[..=heard.last()].iter().filter(|s| s.start + s.duration > moment - MIXTURE_WINDOW);
    sounds_parallel_mode(near, key).then_some(parallel(key))
}

/// Reports whether any of the slices sounds a degree that the parallel mode adds to the key's scale.
pub fn sounds_parallel_mode<'a>(slices: impl IntoIterator<Item = &'a Slice>, key: Key) -> bool {
    let marks = mode_marks(key);
    slices.into_iter().flat_map(|slice| &slice.notes).any(|note| marks.contains(&note.tpc))
}

/// Returns the degrees that the parallel mode adds to a key's scale: the lowered third and sixth that major borrows
/// from minor, and the raised third, the only degree that minor borrows from major, since its sixth and seventh
/// already take either form (Kostka, Payne and Almén 2023, p. 357).
fn mode_marks(key: Key) -> [Tpc; 2] {
    match key.mode {
        Mode::Major => [key.tonic - 3, key.tonic - 4],
        Mode::Minor => [key.tonic + 4, key.tonic + 4],
    }
}

fn parallel(key: Key) -> Key {
    let mode = if key.mode == Mode::Major { Mode::Minor } else { Mode::Major };
    Key::new(key.tonic, mode)
}

#[cfg(test)]
#[path = "parallel_key_offers_tests.rs"]
mod tests;
