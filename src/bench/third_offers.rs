//! Round 62 trial: adds to the chords offered at a moment the triad a third away over the same bass that the notes
//! sounding at the moment spell instead of the leading triad: beside a root-position triad whose fifth is silent
//! and whose sixth above the bass sounds, the triad on that sixth in first inversion (ii6 beside IV); beside a
//! first-inversion triad whose root is silent and whose fifth above the bass sounds, the root-position triad on
//! the bass (IV beside ii6).

use super::layer_offers::{ChordName, LayerOffers};
use super::offer_pool::OfferPool;
use super::runner::EvalConfig;
use crate::heard::Heard;
use crate::pitch::{Tpc, pitch_class};
use crate::theory::chord::Quality;

pub fn add_third(offers: &mut LayerOffers, (heard, pool): (&Heard, &OfferPool), config: &EvalConfig) {
    let Some(first) = pool.within(heard, config.chord_offer_margin).next() else { return };
    let Some(reading) = heard.reading_at(first, heard.now()) else { return };
    if !matches!(reading.quality, Quality::Major | Quality::Minor | Quality::Diminished) {
        return;
    }
    let slice = &heard.slices()[heard.now()];
    let sounds = |tpc: Tpc| slice.notes.iter().any(|n| pitch_class(n.tpc) == pitch_class(tpc));
    let members: Vec<Tpc> = reading.chord().members().collect();
    let (root, third, fifth) = (members[0], members[1], members[2]);
    let chord = match reading.inversion {
        0 => {
            // The sixth above the root, a diatonic third below it: a minor or major third below.
            let below = [root + 3, root - 4].into_iter().find(|&t| sounds(t) && !sounds(fifth));
            below.and_then(|r| triad(r, root, third)).map(|(r, q)| ChordName {
                root: r,
                quality: q,
                inversion: 1,
            })
        }
        1 => {
            let above = [third + 1].into_iter().find(|&t| sounds(t) && !sounds(root));
            above.and_then(|f| triad(third, fifth, f)).map(|(r, q)| ChordName {
                root: r,
                quality: q,
                inversion: 0,
            })
        }
        _ => None,
    };
    if let Some(chord) = chord.filter(|c| !offers.chords.contains(c)) {
        offers.chords.push(chord);
    }
}

/// Returns the root and quality of the triad of three spelled notes, root first, if they spell one.
fn triad(root: Tpc, third: Tpc, fifth: Tpc) -> Option<(Tpc, Quality)> {
    [Quality::Major, Quality::Minor, Quality::Diminished]
        .into_iter()
        .find(|q| q.template() == [0, third - root, fifth - root])
        .map(|q| (root, q))
}
