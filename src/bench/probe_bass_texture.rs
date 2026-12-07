//! Which parts of a score sound at a moment, for the round 17 bass probe.
//! Slices pool every part, so the probe reads the parts from the score itself.

use crate::score::model::{Offset, Score};

const EPSILON: f64 = 1e-6;

/// The parts of a score, with the one that lies lowest on average.
pub struct Parts<'a> {
    score: &'a Score,
    pub count: usize,
    /// The part with the lowest mean pitch.
    pub lowest: Option<u16>,
}

impl<'a> Parts<'a> {
    pub fn new(score: &'a Score) -> Parts<'a> {
        let mut sums: std::collections::BTreeMap<u16, (i64, i64)> = Default::default();
        for note in &score.notes {
            let entry = sums.entry(note.part).or_default();
            *entry = (entry.0 + note.midi as i64, entry.1 + 1);
        }
        let mean = |&(part, (sum, count)): &(&u16, &(i64, i64))| (*sum as f64 / *count as f64, *part);
        let means: Vec<(f64, u16)> = sums.iter().map(|entry| mean(&entry)).collect();
        let lowest = means.iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|&(_, part)| part);
        Parts { score, count: sums.len(), lowest }
    }

    /// Returns the distinct parts sounding at `time`.
    pub fn sounding_at(&self, time: Offset) -> Vec<u16> {
        let sounds = |n: &&crate::score::model::Note| {
            n.onset <= time + EPSILON && n.onset + n.duration > time + EPSILON
        };
        let mut parts: Vec<u16> = self.score.notes.iter().filter(sounds).map(|n| n.part).collect();
        parts.sort_unstable();
        parts.dedup();
        parts
    }

    /// Returns the part of the lowest note sounding at `time`.
    pub fn lowest_part_at(&self, time: Offset) -> Option<u16> {
        let sounds = |n: &&crate::score::model::Note| {
            n.onset <= time + EPSILON && n.onset + n.duration > time + EPSILON
        };
        self.score.notes.iter().filter(sounds).min_by_key(|n| n.midi).map(|n| n.part)
    }

    /// Returns the lowest note of the lowest part sounding at `time`, as (MIDI number, spelling).
    pub fn lowest_part_note_at(&self, time: Offset) -> Option<(i32, crate::pitch::Tpc)> {
        let low = self.lowest?;
        let sounds = |n: &&crate::score::model::Note| {
            n.part == low && n.onset <= time + EPSILON && n.onset + n.duration > time + EPSILON
        };
        self.score.notes.iter().filter(sounds).min_by_key(|n| n.midi).map(|n| (n.midi, n.tpc))
    }

    /// Reports whether a score of three or more parts has its lowest part silent at `time`,
    /// as when a quartet's cello rests and the viola sounds lowest.
    pub fn is_lowest_resting(&self, time: Offset) -> bool {
        self.count >= 3 && self.lowest.is_some_and(|low| !self.sounding_at(time).contains(&low))
    }
}
