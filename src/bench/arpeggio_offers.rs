//! Round 62: adds to the chords offered at a moment the leading chord with the other of its root and third as the
//! bass, where the bass arpeggiates the chord between them. Where a bass leaps between chord members, either note
//! may be taken as the chord's primary bass, which depends on metric placement and duration (Kostka, Payne and
//! Almén 2023, pp. 115, 134).

use super::layer_offers::{ChordName, LayerOffers};
use super::offer_pool::OfferPool;
use super::runner::EvalConfig;
use crate::engine::model::KeyHypothesisId;
use crate::heard::Heard;
use crate::pitch::{Tpc, pitch_class};

/// How long each of the two notes must have been the lowest, under another pitch class, in the segment heard:
/// an eighth note, as the bench asks of an arpeggiated bass, so that a bass that only touches a note does not count.
const LEAST_TIME: f64 = 0.5;
/// How near the moment the note named as the bass must sound as the lowest, in quarter notes.
const REACH: f64 = 1.0;
/// The largest interval in semitones that counts as a step.
const STEP: i32 = 2;

/// Adds to the chords offered at the moment, beyond the limit on chords offered, the chord of the best-scoring
/// hypothesis within the chord offer margin with its bass arpeggiated the other way.
pub fn add_arpeggio(offers: &mut LayerOffers, (heard, pool): (&Heard, &OfferPool), config: &EvalConfig) {
    let Some(first) = pool.within(heard, config.chord_offer_margin).next() else { return };
    let Some(chord) = arpeggiated_bass(heard, first) else { return };
    if !offers.chords.contains(&chord) {
        offers.chords.push(chord);
    }
}

/// Returns the slices of the run of the hypothesis's segments, around the moment, that hold the moment's harmony
/// (its root and triad) in any inversion or with or without a seventh, up to the end of the music heard when the
/// offer is reported: the run as the listener hears it, looking back from that point.
fn harmony_span(heard: &Heard, hypothesis: KeyHypothesisId) -> std::ops::RangeInclusive<usize> {
    let now = heard.now();
    let harmony = |h: KeyHypothesisId| {
        let chord = heard.segment(h).heard.chord;
        (pitch_class(chord.root), chord.quality.triad().unwrap_or(chord.quality))
    };
    let mut end = heard.last() + 1;
    let (mut first, mut last) = (now, now);
    let mut moment_harmony = None;
    for h in heard.path_back(hypothesis) {
        let start = heard.segment(h).heard.start as usize;
        match moment_harmony {
            None if start <= now => {
                moment_harmony = Some(harmony(h));
                first = start;
                last = end - 1;
            }
            None => {}
            Some(held) if harmony(h) == held => first = start,
            Some(_) => break,
        }
        if moment_harmony.is_none() {
            end = start;
        }
    }
    // Segments after the moment's that hold its harmony extend the span forward.
    let mut later: Vec<(usize, (u8, crate::theory::chord::Quality))> = heard
        .path_back(hypothesis)
        .map(|h| (heard.segment(h).heard.start as usize, harmony(h)))
        .take_while(|(start, _)| *start > now)
        .collect();
    later.reverse();
    if let Some(held) = moment_harmony {
        let mut stop = heard.last() + 1;
        for (start, h) in &later {
            if *h != held {
                stop = *start;
                break;
            }
        }
        last = last.max(stop - 1);
    }
    first..=last
}

/// Returns the hypothesis's chord at the moment, in root position or first inversion, with the other of its root
/// and third as the bass, where in the run of its segments holding that harmony each of the two has been the lowest note under another
/// pitch class for a quarter note or more, the other was reached by a leap from a chord member, and it sounds as
/// the lowest within a quarter note of the moment, in the music heard by the time the offer is reported.
pub fn arpeggiated_bass(heard: &Heard, hypothesis: KeyHypothesisId) -> Option<ChordName> {
    let segment = heard.segment_at(hypothesis, heard.now())?;
    let chord = ChordName::of(&segment.label());
    let other = match chord.inversion {
        0 => 1,
        1 => 0,
        _ => return None,
    };
    let members: Vec<Tpc> = segment.heard.chord.members().collect();
    let (own, bass) = (members[chord.inversion as usize], members[other as usize]);
    let slices = heard.slices();
    let is_lowest = |i: usize, note: Tpc| {
        let mut classes: Vec<u8> = slices[i].notes.iter().map(|n| pitch_class(n.tpc)).collect();
        classes.sort_unstable();
        classes.dedup();
        classes.len() >= 2 && slices[i].bass().is_some_and(|b| pitch_class(b.tpc) == pitch_class(note))
    };
    let span = harmony_span(heard, hypothesis);
    let time =
        |note: Tpc| span.clone().filter(|&i| is_lowest(i, note)).map(|i| slices[i].duration).sum::<f64>();
    let is_member = |i: usize| {
        slices[i].bass().is_some_and(|b| segment.heard.chord.member_index_enharmonic(b.tpc).is_some())
    };
    let is_leapt_to = |i: usize| {
        let (now, before) = (slices[i].bass().map(|b| b.midi), slices[i - 1].bass().map(|b| b.midi));
        is_member(i - 1) && before.zip(now).is_some_and(|(b, n)| (b - n).abs() > STEP)
    };
    let moment = slices[heard.now()].start;
    let is_near =
        |i: usize| slices[i].start + slices[i].duration > moment - REACH && slices[i].start < moment + REACH;
    let lowest: Vec<usize> = span.clone().filter(|&i| is_lowest(i, bass)).collect();
    let is_arpeggiated = time(own) >= LEAST_TIME
        && time(bass) >= LEAST_TIME
        && lowest.iter().any(|&i| i > 0 && is_leapt_to(i))
        && lowest.iter().any(|&i| is_near(i));
    is_arpeggiated.then_some(ChordName { inversion: other, ..chord })
}
