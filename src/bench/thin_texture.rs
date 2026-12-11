//! Finds the moments whose notes state no chord: a single line, bare octaves or two voices whose notes, over a
//! quarter note on either side, hold no complete triad. There the harmony is implied rather than stated, and
//! the notes alone do not decide between several readings (Kostka, Payne and Almén 2023, pp. 131, 153, 213;
//! Temperley 2001, pp. 159–160). The verdicts judge such moments apart from the rest.

/// How far on either side of a frame the notes are read, in frames: a quarter note.
pub const REACH_FRAMES: usize = 8;

/// The most pitch classes that may sound together anywhere near a frame whose texture is thin.
pub(super) const MOST_SOUNDING_TOGETHER: u32 = 2;

/// Returns, for each frame, whether its texture is thin: some note sounds within a quarter note of it, no
/// moment there sounds more than two pitch classes together, and the pitch classes sounding there, taken
/// together, hold no complete triad and no dominant seventh's root, third and seventh.
/// `sounding` gives the pitch classes sounding at each frame, one bit each.
pub fn thin_frames(sounding: &[u16]) -> Vec<bool> {
    (0..sounding.len())
        .map(|frame| {
            let window =
                &sounding[frame.saturating_sub(REACH_FRAMES)..(frame + REACH_FRAMES).min(sounding.len())];
            let together = window.iter().map(|mask| mask.count_ones()).max().unwrap_or(0);
            let heard = window.iter().fold(0, |all, mask| all | mask);
            heard != 0 && together <= MOST_SOUNDING_TOGETHER && !states_chord(heard)
        })
        .collect()
}

/// The intervals above a root, in semitones, that make a chord stated by the notes: the third and fifth of
/// each triad, and the major third and minor seventh of a dominant seventh, whose fifth is often left out.
const STATED_CHORDS: [[u8; 2]; 5] = [[4, 7], [3, 7], [3, 6], [4, 8], [4, 10]];

/// Reports whether the pitch classes hold every note of a triad, or a dominant seventh without its fifth.
pub(super) fn states_chord(pitch_classes: u16) -> bool {
    let has = |pc: u8| pitch_classes & (1 << (pc % 12)) != 0;
    (0..12u8).filter(|&root| has(root)).any(|root| {
        STATED_CHORDS.iter().any(|intervals| intervals.iter().all(|&interval| has(root + interval)))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mask(pitch_classes: &[u8]) -> u16 {
        pitch_classes.iter().fold(0, |mask, pc| mask | 1 << pc)
    }

    /// Sixteen frames of each set of pitch classes in turn.
    fn frames(sets: &[&[u8]]) -> Vec<u16> {
        sets.iter().flat_map(|set| std::iter::repeat_n(mask(set), 16)).collect()
    }

    #[test]
    fn bare_octaves_are_thin() {
        assert!(thin_frames(&frames(&[&[7], &[7]]))[16]);
    }

    #[test]
    fn two_voices_in_tenths_that_hold_no_triad_are_thin() {
        assert!(thin_frames(&frames(&[&[7, 10], &[5, 9]]))[16]);
    }

    #[test]
    fn a_line_that_arpeggiates_a_triad_is_not_thin() {
        let arpeggio: Vec<u16> =
            [0u8, 4, 7, 4].iter().flat_map(|&pc| std::iter::repeat_n(mask(&[pc]), 4)).collect();
        assert!(!thin_frames(&arpeggio)[8]);
    }

    #[test]
    fn three_pitch_classes_struck_together_are_not_thin() {
        assert!(!thin_frames(&frames(&[&[0, 2, 5]]))[8]);
    }

    #[test]
    fn a_dominant_seventh_without_its_fifth_is_stated() {
        assert!(!thin_frames(&frames(&[&[7, 11], &[5, 11]]))[16]);
    }

    #[test]
    fn silence_is_not_thin() {
        assert!(!thin_frames(&[0; 32])[16]);
    }
}
