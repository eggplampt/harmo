//! The score representation consumed by the engine.

use crate::pitch::Tpc;
use serde::Serialize;

/// Time in quarter notes from the start of the score.
pub type Offset = f64;

#[derive(Clone, Debug, Serialize)]
pub struct Note {
    pub onset: Offset,
    pub duration: Offset,
    pub tpc: Tpc,
    pub midi: i32,
    pub part: u16,
    /// The voice within the part, as MusicXML numbers it (1 when the score gives none).
    /// Voices are numbered across the part's staves, so a piano's left hand usually starts at 5.
    pub voice: u16,
    /// True when the note continues a tied note, so it is not a new attack.
    pub tied_from_previous: bool,
    pub has_fermata: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct Measure {
    /// The measure number as written in the score, e.g. "0", "12" or "12a".
    pub number: String,
    pub start: Offset,
    pub duration: Offset,
    pub beats: u32,
    pub beat_type: u32,
}

impl Measure {
    /// The duration implied by the time signature, which pickup measures fall short of.
    pub fn nominal_duration(&self) -> Offset {
        self.beats as f64 * 4.0 / self.beat_type as f64
    }
}

/// A key signature and the time from which it is in force.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct KeySignature {
    pub start: Offset,
    /// The number of sharps (positive) or flats (negative) at sounding pitch,
    /// which is also the TPC of the tonic of the signature's major key.
    pub fifths: Tpc,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct Score {
    pub notes: Vec<Note>,
    pub measures: Vec<Measure>,
    /// The times at which a note under a fermata ends, in order and without repeats.
    pub fermata_ends: Vec<Offset>,
    /// The key signatures of the first part, in order of time.
    pub key_signatures: Vec<KeySignature>,
}

impl Score {
    pub fn end(&self) -> Offset {
        self.measures.last().map(|m| m.start + m.duration).unwrap_or(0.0)
    }

    /// Returns the score as heard up to `time`: the notes begun by then, cut off there, and the bars begun by then.
    pub fn heard_until(&self, time: Offset) -> Score {
        const EPSILON: f64 = 1e-6;
        let cut_off = |note: &Note| Note { duration: note.duration.min(time - note.onset), ..note.clone() };
        let begun = |start: Offset| start < time - EPSILON;
        Score {
            notes: self.notes.iter().filter(|note| begun(note.onset)).map(cut_off).collect(),
            measures: self.measures.iter().filter(|m| begun(m.start)).cloned().collect(),
            fermata_ends: self.fermata_ends.iter().copied().filter(|&end| end <= time + EPSILON).collect(),
            key_signatures: self.key_signatures.iter().copied().filter(|k| begun(k.start)).collect(),
        }
    }

    /// Returns the score as heard up to the end of its first `bars` bars, or the whole score if it has no more.
    pub fn first_bars(&self, bars: usize) -> Score {
        match self.measures.get(bars) {
            Some(next) => self.heard_until(next.start),
            None => self.clone(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(onset: Offset, duration: Offset) -> Note {
        Note {
            onset,
            duration,
            tpc: 0,
            midi: 60,
            part: 0,
            voice: 1,
            tied_from_previous: false,
            has_fermata: false,
        }
    }

    fn bar(number: &str, start: Offset) -> Measure {
        Measure { number: number.into(), start, duration: 4.0, beats: 4, beat_type: 4 }
    }

    /// Two bars of four quarter notes: a note that fills the first and reaches into the second, and one in the second.
    fn two_bars() -> Score {
        Score {
            notes: vec![note(0.0, 6.0), note(4.0, 4.0)],
            measures: vec![bar("1", 0.0), bar("2", 4.0)],
            ..Score::default()
        }
    }

    #[test]
    fn the_first_bars_keep_the_notes_begun_in_them() {
        assert_eq!(two_bars().first_bars(1).notes.len(), 1);
    }

    #[test]
    fn a_note_held_past_the_last_bar_kept_ends_with_it() {
        assert_eq!(two_bars().first_bars(1).notes[0].duration, 4.0);
    }

    #[test]
    fn the_first_bars_end_where_the_next_bar_began() {
        assert_eq!(two_bars().first_bars(1).end(), 4.0);
    }

    #[test]
    fn asking_for_more_bars_than_there_are_keeps_the_whole_score() {
        assert_eq!(two_bars().first_bars(5).notes.len(), 2);
    }
}
