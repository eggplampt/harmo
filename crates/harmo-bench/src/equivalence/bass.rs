//! The bass practice equivalence: two inversions of one chord, where one names the lowest sounding
//! chord tone and the other the chord tone struck at the chord's onset.
//!
//! Kostka, Payne and Almén (2023, p. 134) decide which note is a chord's bass
//! by "metric placement, duration, and register"; see also Caplin (Cadence, pp. 59–60).

use harmo::pitch::pitch_class;
use harmo::theory::label::Label;
use harmo::theory::label::equivalence::{is_same_but_inversion, is_tonic_six_four};

/// Marks a pitch class that does not sound in a frame.
pub const SILENT: u8 = u8::MAX;

/// The two candidate basses of one of the expert's labels, as pitch classes,
/// when they differ: the chord tone struck at its onset and the lowest chord tone in its span.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TwoBasses {
    pub struck: u8,
    pub lowest: u8,
}

impl TwoBasses {
    /// Reads the two basses of the label over its span,
    /// given for each frame the lowest MIDI pitch sounding in each pitch class.
    /// Returns `None` when they are the same pitch class or no chord tone sounds.
    pub fn new(label: &Label, lowest_midi: &[[u8; 12]]) -> Option<TwoBasses> {
        let members: Vec<u8> = label.chord().members().map(pitch_class).collect();
        let lowest_member = |frame: &[u8; 12]| {
            let sounding = members.iter().filter(|&&pc| frame[pc as usize] != SILENT);
            sounding.min_by_key(|&&pc| frame[pc as usize]).map(|&pc| (frame[pc as usize], pc))
        };
        let (_, struck) = lowest_member(lowest_midi.first()?)?;
        let (_, lowest) = lowest_midi.iter().filter_map(lowest_member).min_by_key(|&(midi, _)| midi)?;
        (struck != lowest).then_some(TwoBasses { struck, lowest })
    }

    /// Reports whether the label and the expert's name the same chord with one of the two basses each.
    /// A tonic six-four is left out, since it may be cadential,
    /// and reading it as the tonic in another inversion is a different reading.
    pub fn credits(&self, label: &Label, truth: &Label) -> bool {
        let basses = (pitch_class(label.bass()), pitch_class(truth.bass()));
        let takes_both = basses == (self.struck, self.lowest) || basses == (self.lowest, self.struck);
        let has_six_four = is_tonic_six_four(label) || is_tonic_six_four(truth);
        label.inversion != truth.inversion
            && is_same_but_inversion(label, truth)
            && takes_both
            && !has_six_four
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use harmo::pitch::tpc_from_name;
    use harmo::theory::chord::{Chord, Quality};
    use harmo::theory::key::Key;

    fn tonic(bass: &str) -> Label {
        let chord = Chord::new(tpc_from_name("C").unwrap(), Quality::Major);
        Label::new(Key::parse("C", "major").unwrap(), None, chord, tpc_from_name(bass).unwrap())
    }

    /// A frame sounding the given MIDI pitches.
    fn frame(pitches: &[u8]) -> [u8; 12] {
        let mut lowest = [SILENT; 12];
        for &midi in pitches {
            let pc = (midi % 12) as usize;
            lowest[pc] = lowest[pc].min(midi);
        }
        lowest
    }

    /// I struck over E3 on the beat, then C2 below it.
    fn struck_e_then_low_c() -> Option<TwoBasses> {
        TwoBasses::new(&tonic("C"), &[frame(&[52, 67, 72]), frame(&[36, 52, 67])])
    }

    #[test]
    fn reads_the_struck_and_the_lowest_bass() {
        assert_eq!(struck_e_then_low_c(), Some(TwoBasses { struck: 4, lowest: 0 }));
    }

    #[test]
    fn has_no_two_basses_when_the_struck_bass_is_lowest() {
        assert_eq!(TwoBasses::new(&tonic("C"), &[frame(&[36, 52]), frame(&[40, 55])]), None);
    }

    #[test]
    fn passes_over_nonchord_tones_below_the_chord() {
        let low_d = TwoBasses::new(&tonic("C"), &[frame(&[38, 52, 67]), frame(&[52, 60])]);
        assert_eq!(low_d, None);
    }

    #[test]
    fn credits_the_lowest_bass_against_the_struck_one() {
        assert!(struck_e_then_low_c().unwrap().credits(&tonic("C"), &tonic("E")));
    }

    #[test]
    fn credits_the_struck_bass_against_the_lowest_one() {
        assert!(struck_e_then_low_c().unwrap().credits(&tonic("E"), &tonic("C")));
    }

    #[test]
    fn does_not_credit_a_tonic_six_four() {
        let struck_g_then_low_c = TwoBasses { struck: 7, lowest: 0 };
        assert!(!struck_g_then_low_c.credits(&tonic("C"), &tonic("G")));
    }

    #[test]
    fn does_not_credit_a_bass_that_is_neither() {
        assert!(!struck_e_then_low_c().unwrap().credits(&tonic("G"), &tonic("C")));
    }
}
