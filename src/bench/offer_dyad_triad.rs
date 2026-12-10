//! Offers the other triad that holds the two notes sounding over the first reading's bass. Where only two voices
//! sound, "the chords are necessarily incomplete" (Kostka, Payne and Almén 2023, p. 153), and the notes alone leave
//! the harmony open (Temperley 2001, pp. 159–160). A bass and the note a third or a sixth above it belong to two
//! triads in a key: with the third in the bass, a triad whose root is silent may be heard as the root-position triad
//! a third above, and where IV and ii6 share a function "either analysis is correct" (Kostka, Payne and Almén 2023,
//! pp. 121–122); in three parts, the fifth of a triad is often omitted (p. 82).

use std::sync::LazyLock;

use crate::engine::model::{Function, KeyHypothesisId};
use crate::heard::Heard;
use crate::pitch::{Tpc, pitch_class};
use crate::rules::function_vocabulary::interpret;
use crate::theory::chord::{Chord, Quality};
use crate::theory::key::{Key, Mode};
use crate::theory::label::Label;

/// Whether the other triad is offered whatever its own note does, rather than only where that note is silent too,
/// as `HARMO_R67_DYAD=any` asks (`silent`, the default, asks for the note to be silent).
static IS_ANY_OTHER_NOTE: LazyLock<bool> =
    LazyLock::new(|| std::env::var("HARMO_R67_DYAD").is_ok_and(|value| value == "any"));

/// The degrees of the harmonic minor scale, in fifths above the tonic: the natural minor scale with the leading
/// tone in place of the subtonic.
const HARMONIC_MINOR: [i32; 7] = [0, 2, -3, -1, 1, -4, 5];

/// Returns the first reading offered, in its key, as the other triad over the same bass that `dyad_triad` gives for
/// the notes heard over its segment by now, with its holder, where it is not offered yet.
pub fn dyad_triad_reading(
    heard: &Heard,
    offered: &[(KeyHypothesisId, Label)],
) -> Option<(KeyHypothesisId, Label)> {
    let &(holder, first) = offered.first()?;
    let label = heard_dyad_triad(heard, holder)?;
    let is_new = label != first && !offered.iter().any(|(_, seen)| *seen == label);
    is_new.then_some((holder, label))
}

/// Returns the other triad that `dyad_triad` gives for the reading of a hypothesis's segment covering the moment,
/// from the notes sounding over that segment from its start up to the last slice heard.
pub fn heard_dyad_triad(heard: &Heard, hypothesis: KeyHypothesisId) -> Option<Label> {
    let segment = heard.segment_covering(hypothesis, heard.now())?;
    let (first, end) = segment.slices;
    let notes = heard.slices()[first..end].iter().flat_map(|slice| &slice.notes);
    let sounding = notes.fold(0u16, |classes, note| classes | 1 << pitch_class(note.tpc));
    dyad_triad(&segment.label, sounding, *IS_ANY_OTHER_NOTE)
}

/// Returns, for a triad of which only the bass and one member a third or a sixth above it sound among the pitch
/// classes `sounding` (one bit each), the other triad of the reading's key that holds those two notes, over the
/// same bass, as the key's scale builds it: in minor, from the harmonic minor scale where both melodic scales
/// would serve. With `any_other_note` false, the other triad's own note must be silent as well.
pub fn dyad_triad(reading: &Label, sounding: u16, any_other_note: bool) -> Option<Label> {
    let chord = reading.chord();
    if !matches!(chord.quality, Quality::Major | Quality::Minor | Quality::Diminished | Quality::Augmented) {
        return None;
    }
    let members: Vec<Tpc> = chord.members().collect();
    let sounds = |tpc: Tpc| sounding & (1 << pitch_class(tpc)) != 0;
    let heard: Vec<usize> = (0..3).filter(|&index| sounds(members[index])).collect();
    let is_dyad_over_bass = heard.len() == 2 && heard.contains(&(reading.inversion as usize));
    if !is_dyad_over_bass {
        return None;
    }
    let other = match heard[..] {
        [0, 1] => triad_below(reading.key, members[0], members[1]),
        [1, 2] => triad_above(reading.key, members[1], members[2]),
        _ => None,
    }?;
    let own_note = other.members().find(|&member| !members.contains(&member))?;
    if !any_other_note && sounds(own_note) {
        return None;
    }
    Some(Label::new(reading.key, None, other, reading.bass()))
}

/// Returns the triad of the key with `lower` as its third and `upper` as its fifth.
fn triad_below(key: Key, lower: Tpc, upper: Tpc) -> Option<Chord> {
    let roots = [(lower - 4, Quality::Major), (lower + 3, Quality::Minor), (lower + 3, Quality::Diminished)];
    let fits = |chord: &Chord| chord.members().skip(1).eq([lower, upper]);
    scale_triad(key, roots.map(|(root, quality)| Chord::new(root, quality)).into_iter().filter(fits))
}

/// Returns the triad of the key with `lower` as its root and `upper` as its third.
fn triad_above(key: Key, lower: Tpc, upper: Tpc) -> Option<Chord> {
    let qualities = [Quality::Major, Quality::Minor, Quality::Diminished];
    let fits = |chord: &Chord| chord.members().take(2).eq([lower, upper]);
    scale_triad(key, qualities.map(|quality| Chord::new(lower, quality)).into_iter().filter(fits))
}

/// Returns the candidate that the vocabulary reads as a diatonic chord of the key, preferring in minor one whose
/// notes all lie in the harmonic minor scale.
fn scale_triad(key: Key, candidates: impl Iterator<Item = Chord>) -> Option<Chord> {
    let is_diatonic = |chord: &Chord| interpret(key, *chord).contains(&Function::diatonic(key));
    let is_harmonic = |chord: &Chord| {
        key.mode == Mode::Major
            || chord.members().all(|member| HARMONIC_MINOR.contains(&(member - key.tonic)))
    };
    let diatonic: Vec<Chord> = candidates.filter(is_diatonic).collect();
    diatonic.iter().find(|chord| is_harmonic(chord)).or(diatonic.first()).copied()
}

#[cfg(test)]
#[path = "offer_dyad_triad_tests.rs"]
mod tests;
