//! Offers, beside a first reading offered alone, the chord heard at the beat: the triad of the first reading's
//! key whose members account for most of what sounds in the beat, where its root is not the first reading's.
//! A segment's chord is decided over the whole segment, so a chord that an expert hears for one beat, such as
//! ii6 within a bar heard as IV, is not offered once the segment is held as one chord.

use super::beat_figure::figure_between;
use crate::engine::model::KeyHypothesisId;
use crate::heard::Heard;
use crate::pitch::Tpc;
use crate::score::model::Offset;
use crate::theory::chord::{Chord, Quality};
use crate::theory::key::Key;
use crate::theory::label::Label;

/// The metric level from which a slice's onset counts as a beat.
const BEAT_LEVEL: u8 = 2;
const TRIADS: [Quality; 3] = [Quality::Major, Quality::Minor, Quality::Diminished];

/// Returns the chord heard at the beat in the first reading's key, where the first reading is the only one
/// offered and the chord's root differs from it.
pub fn beat_chord_reading(
    heard: &Heard,
    offered: &[(KeyHypothesisId, Label)],
) -> Option<(KeyHypothesisId, Label)> {
    let [(holder, first)] = offered else { return None };
    let window = beat_window(heard);
    let durations = sounding_durations(heard, window);
    let struck = struck_at(heard, window.0);
    let holds_struck = |chord: &Chord| struck.iter().all(|&tpc| chord.member_index(tpc).is_some());
    if holds_struck(&first.chord()) {
        return None;
    }
    let chord = best_triad(first.key, &durations, &holds_struck)?;
    if chord.root == first.root {
        return None;
    }
    let label = Label::new(first.key, None, chord, chord.root);
    Some((*holder, figure_between(heard.slices(), label, window)))
}

/// Returns the beat that the slice heard now lies in: from the last onset on a beat to the next one,
/// cut at two quarter notes and at the end of the music heard.
fn beat_window(heard: &Heard) -> (Offset, Offset) {
    let (slices, now, last) = (heard.slices(), heard.now(), heard.last());
    let onset = (0..=now).rev().find(|&i| slices[i].metric_level >= BEAT_LEVEL).unwrap_or(now);
    let next_beat = (now + 1..=last).find(|&i| slices[i].metric_level >= BEAT_LEVEL);
    let heard_end = slices[last].start + slices[last].duration;
    let end = next_beat.map_or(heard_end, |i| slices[i].start).min(heard_end);
    (slices[onset].start, end.min(slices[onset].start + 2.0))
}

/// Returns how long each spelled pitch sounds within the window.
fn sounding_durations(heard: &Heard, (onset, end): (Offset, Offset)) -> Vec<(Tpc, Offset)> {
    let mut durations: Vec<(Tpc, Offset)> = Vec::new();
    for slice in &heard.slices()[..=heard.last()] {
        let overlap = (slice.start + slice.duration).min(end) - slice.start.max(onset);
        if overlap <= 0.0 {
            continue;
        }
        for note in &slice.notes {
            match durations.iter_mut().find(|(tpc, _)| *tpc == note.tpc) {
                Some((_, total)) => *total += overlap,
                None => durations.push((note.tpc, overlap)),
            }
        }
    }
    durations
}

/// Returns the spelled pitches sounding at the time.
fn struck_at(heard: &Heard, time: Offset) -> Vec<Tpc> {
    let slices = &heard.slices()[..=heard.last()];
    let at = slices.partition_point(|s| s.start <= time + 1e-6).saturating_sub(1);
    let mut tpcs: Vec<Tpc> = slices[at].notes.iter().map(|n| n.tpc).collect();
    tpcs.dedup();
    tpcs
}

/// Returns how long the chord's members sound in all.
fn weight(chord: &Chord, durations: &[(Tpc, Offset)]) -> Offset {
    let sounds = |tpc: Tpc| durations.iter().find(|(t, _)| *t == tpc).map_or(0.0, |(_, d)| *d);
    chord.members().map(sounds).sum()
}

/// Returns the triad of the key, built on a sounding pitch, whose root and third sound and whose members
/// sound longest in all.
fn best_triad(key: Key, durations: &[(Tpc, Offset)], admits: &dyn Fn(&Chord) -> bool) -> Option<Chord> {
    let sounds = |tpc: Tpc| durations.iter().find(|(t, _)| *t == tpc).map_or(0.0, |(_, d)| *d);
    let candidates = durations.iter().flat_map(|&(root, _)| TRIADS.map(|quality| Chord::new(root, quality)));
    let in_key = |chord: &Chord| chord.members().all(|member| key.is_scale_tone(member));
    let root_and_third = |chord: &Chord| chord.members().take(2).all(|member| sounds(member) > 0.0);
    let weight = |chord: &Chord| weight(chord, durations);
    candidates
        .filter(|chord| in_key(chord) && root_and_third(chord) && admits(chord))
        .max_by(|a, b| weight(a).total_cmp(&weight(b)))
}
