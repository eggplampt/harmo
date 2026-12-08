//! The melody whose gaps the gap rule reads: the notes of one voice, as the score writes them.

use crate::score::model::Score;

/// A note of the melody: when it begins and how long it sounds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MelodyNote {
    pub onset: f64,
    pub duration: f64,
}

/// Returns the melody of a score: the first voice of its first part, which in the corpora is the soprano
/// of a chorale, the right hand's upper voice in piano music and the first violin in a quartet. Where the
/// voice sounds several notes at once, the melody takes the highest, held for the longest of them.
pub fn melody_of(score: &Score) -> Vec<MelodyNote> {
    let in_first_part = || score.notes.iter().filter(|note| note.part == 0);
    let Some(voice) = in_first_part().map(|note| note.voice).min() else { return vec![] };
    let mut notes: Vec<(f64, f64, i32)> = in_first_part()
        .filter(|note| note.voice == voice && !note.tied_from_previous)
        .map(|note| (note.onset, note.duration, note.midi))
        .collect();
    notes.sort_by(|a, b| a.0.total_cmp(&b.0).then(b.2.cmp(&a.2)));
    let mut melody: Vec<MelodyNote> = Vec::with_capacity(notes.len());
    for (onset, duration, _) in notes {
        match melody.last_mut() {
            Some(last) if (last.onset - onset).abs() < 1e-6 => last.duration = last.duration.max(duration),
            _ => melody.push(MelodyNote { onset, duration }),
        }
    }
    melody
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::score::model::Note;

    fn note(onset: f64, midi: i32, part: u16, voice: u16) -> Note {
        let tpc = 0;
        let (tied_from_previous, has_fermata) = (false, false);
        Note { onset, duration: 1.0, tpc, midi, part, voice, tied_from_previous, has_fermata }
    }

    #[test]
    fn the_melody_is_the_first_voice_of_the_first_part() {
        let notes = vec![note(0.0, 60, 0, 1), note(1.0, 72, 0, 5), note(2.0, 79, 1, 1), note(3.0, 62, 0, 1)];
        let score = Score { notes, ..Score::default() };
        let onsets: Vec<f64> = melody_of(&score).iter().map(|n| n.onset).collect();
        assert_eq!(onsets, vec![0.0, 3.0]);
    }

    #[test]
    fn a_chord_in_the_melody_counts_once() {
        let score = Score { notes: vec![note(0.0, 60, 0, 1), note(0.0, 64, 0, 1)], ..Score::default() };
        assert_eq!(melody_of(&score).len(), 1);
    }
}
