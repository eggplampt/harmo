//! Decides, for each minor key,
//! whether a slice is heard against the natural minor profile rather than the harmonic minor one.
//!
//! A minor key is established by its raised leading tone,
//! or by a piece that opens on its tonic triad. Once the key is established,
//! a later stretch without the raised leading tone is heard
//! as the natural form of the same minor key, whose seventh degree is the subtonic,
//! rather than as its relative major.

use crate::memory::pitch::PitchMemory;
use crate::pitch::pitch_class;
use crate::score::slicing::Slice;

/// The raised leading tone, in semitones above the tonic.
const LEADING_TONE: usize = 11;

/// Reports whether the minor key on the tonic pitch class `tonic` is scored with the natural minor
/// profile at a slice: it was established earlier, by its raised leading tone or by the piece's opening
/// chord, and its raised leading tone has not sounded in the last `look_back` quarter notes
/// or in the slice itself.
pub fn is_modal_minor(memory: &PitchMemory, slice: &Slice, tonic: usize, look_back: f64) -> bool {
    let leading_tone = (tonic + LEADING_TONE) % 12;
    let is_established = memory.heard_before[leading_tone] || memory.opening_minor_tonic == Some(tonic);
    let sounds = |pc: usize| slice.notes.iter().any(|note| pitch_class(note.tpc) as usize == pc);
    let is_recent = memory.last_ended[leading_tone] > slice.start - look_back || sounds(leading_tone);
    is_established && !is_recent
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::memory::MemoryParams;
    use crate::memory::pitch::PITCH;
    use crate::pitch::tpc_from_name;
    use crate::score::slicing::SliceNote;

    /// Builds a four-quarter-note slice whose notes rise from the first name.
    fn slice(start: f64, names: &[&str]) -> Slice {
        let notes = names
            .iter()
            .enumerate()
            .map(|(i, name)| SliceNote {
                tpc: tpc_from_name(name).unwrap(),
                midi: 48 + 4 * i as i32,
                attacked: true,
                onset_level: 0,
                part: 0,
                melody: false,
            })
            .collect();
        Slice {
            start,
            duration: 4.0,
            notes,
            measure: start as usize / 4,
            metric_level: 0,
            phrase: 0,
            key_signature: None,
            replaces_ending: None,
        }
    }

    fn is_modal(slices: &[Slice], index: usize, tonic: &str) -> bool {
        let memory = PitchMemory::of_every_slice(slices, MemoryParams::default().of(&PITCH));
        let tonic = pitch_class(tpc_from_name(tonic).unwrap()) as usize;
        is_modal_minor(&memory[index], &slices[index], tonic, 64.0)
    }

    #[test]
    fn a_minor_key_is_modal_once_its_leading_tone_has_faded() {
        let slices = [slice(0.0, &["E", "G#", "B"]), slice(80.0, &["G", "B", "D"])];
        assert!(is_modal(&slices, 1, "A"));
    }

    #[test]
    fn a_minor_key_whose_leading_tone_never_sounded_is_not_modal() {
        let slices = [slice(0.0, &["C", "E", "G"]), slice(80.0, &["G", "B", "D"])];
        assert!(!is_modal(&slices, 1, "A"));
    }

    #[test]
    fn a_minor_key_whose_leading_tone_sounded_recently_is_not_modal() {
        let slices = [slice(0.0, &["E", "G#", "B"]), slice(40.0, &["G", "B", "D"])];
        assert!(!is_modal(&slices, 1, "A"));
    }

    #[test]
    fn a_leading_tone_still_to_come_does_not_count_as_recent() {
        let slices = [slice(0.0, &["E", "G#", "B"]), slice(80.0, &["G", "B", "D"]), slice(84.0, &["G#"])];
        assert!(is_modal(&slices, 1, "A"));
    }

    #[test]
    fn a_piece_opening_on_a_minor_triad_makes_its_key_modal() {
        let slices = [slice(0.0, &["A", "C", "E"]), slice(4.0, &["G", "B", "D"])];
        assert!(is_modal(&slices, 1, "A"));
    }

    #[test]
    fn a_minor_triad_over_its_third_does_not_establish_its_key() {
        let slices = [slice(0.0, &["C", "E", "A"]), slice(4.0, &["G", "B", "D"])];
        assert!(!is_modal(&slices, 1, "A"));
    }
}
