//! Whether a dominant's seventh is only a brief, passing tone, after which the dominant sounds as a triad
//! (`cadence.brief_seventh`).

use super::detector::Moment;
use crate::engine::model::KeySegment;
use crate::score::slicing::Slice;
use crate::theory::key::{Degree, Key};

/// How long after the dominant's arrival the seventh must have stopped sounding, and how long it must then
/// stay away, in quarter notes: as far as the listener hears ahead of a moment.
const HEARD_AHEAD: f64 = 2.0;

/// The longest that a brief seventh may sound in all, in quarter notes (form C).
const BRIEF: f64 = 1.0;

const EPSILON: f64 = 1e-6;

/// Which form of the rule applies, read from `HARMO_BRIEF_SEVENTH` while the forms are compared:
/// `A`, `B` or `C`, or none.
pub(super) fn form() -> Option<char> {
    std::env::var("HARMO_BRIEF_SEVENTH").ok().and_then(|form| form.chars().next())
}

/// Returns whether the seventh of the dominant that arrives with `arrival` is brief: it sounds within what
/// the listener hears ahead of the arrival and stops before the end of it, and it does not sound again for as
/// far as the listener hears ahead of the moment it stops, or as far as the moment is heard.
/// Form B also asks that the bass not reach the tonic or the submediant in that time, and form C that the
/// seventh sound for no more than a quarter note in all.
pub(super) fn has_brief_seventh(moment: &Moment, arrival: &KeySegment, key: Key) -> bool {
    let Some(form) = form() else { return false };
    let slices = moment.slices;
    let onset = arrival.heard.start as usize;
    let window_end = slices[onset].start + HEARD_AHEAD;
    let seventh = key.tpc_of(Degree { number: 4, alteration: 0 });
    let with_seventh = |slice: &Slice| slice.notes.iter().any(|note| note.tpc == seventh);
    let window = slices[onset..].iter().take_while(|s| s.start < window_end - EPSILON);
    let sounding: Vec<&Slice> = window.filter(|s| with_seventh(s)).collect();
    let Some(last) = sounding.last() else { return false };
    let gone = last.start + last.duration;
    let length: f64 = sounding.iter().map(|s| s.duration).sum();
    if gone >= window_end - EPSILON || (form == 'C' && length > BRIEF + EPSILON) {
        return false;
    }
    let away_until = (gone + HEARD_AHEAD).min(moment.heard_until);
    let resolutions = [key.tonic, key.tpc_of(Degree { number: 6, alteration: 0 })];
    let resolves = |slice: &Slice| slice.bass().is_some_and(|bass| resolutions.contains(&bass.tpc));
    let after = slices.iter().skip_while(|s| s.start < gone - EPSILON);
    let mut after = after.take_while(|s| s.start < away_until - EPSILON).peekable();
    after.peek().is_some() && after.all(|slice| !with_seventh(slice) && !(form == 'B' && resolves(slice)))
}
