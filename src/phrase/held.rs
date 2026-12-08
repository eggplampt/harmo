//! The phrase division held after each slice, from the cadences of the reading held after it.

use super::Evidence;
use super::division::Division;
use super::reader::{Music, Reading};
use super::score::PIECE_END;
use crate::cadence::Cadence;
use crate::score::slicing::Slice;

/// Returns the slices of the phrase endings held after each slice, given the cadences of the reading
/// held after each slice. A division is held on nothing beyond the end of its slice.
pub fn ending_slices_held(
    music: &Music,
    cadences_held: &[Vec<Cadence>],
    evidence: Evidence,
) -> Vec<Vec<usize>> {
    let mut hearing: Option<Hearing> = None;
    let mut held = Vec::with_capacity(cadences_held.len());
    for (at, cadences) in cadences_held.iter().enumerate() {
        // Successive slices mostly hold the same cadences, and with them the same division.
        let current = hearing.take().filter(|hearing| hearing.cadences == cadences);
        let current = current.unwrap_or_else(|| Hearing::of(music, cadences, evidence));
        held.push(current.ending_slices_after(music.slices, at));
        hearing = Some(current);
    }
    held
}

/// The candidates and the divisions that one list of cadences gives.
struct Hearing<'a> {
    cadences: &'a [Cadence],
    reading: Reading,
    division: Division,
}

impl Hearing<'_> {
    fn of<'a>(music: &Music, cadences: &'a [Cadence], evidence: Evidence) -> Hearing<'a> {
        let reading = Reading::new(music, cadences, evidence);
        let mut division = reading.phrasing().divide();
        // Before the piece is over, a listener does not know its last note to be the last.
        // Taking `phrase.piece_end` from the score leaves the division before that note as it was.
        if let Some(best) = division.best.last_mut() {
            *best -= PIECE_END;
        }
        Hearing { cadences, reading, division }
    }

    fn ending_slices_after(&self, slices: &[Slice], at: usize) -> Vec<usize> {
        let phrasing = self.reading.phrasing();
        let is_over = at + 1 == slices.len();
        let endings = if is_over {
            phrasing.top_endings(&self.division)
        } else {
            phrasing.endings_held(&self.division, slices[at].start + slices[at].duration)
        };
        endings.into_iter().map(|index| self.reading.candidates[index].slice).collect()
    }
}
