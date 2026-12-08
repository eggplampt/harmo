//! The detector's judgment that a segment completes a cadence, with the segments it read to decide.

use super::{Cadence, CadenceKind};
use crate::engine::model::KeySegment;
use crate::theory::key::Key;
use serde::Serialize;

/// The detector's judgment that a segment completes a cadence: its type, the key it confirms,
/// and the segments it read to decide.
#[derive(Clone, Debug)]
pub struct Judgment {
    pub kind: CadenceKind,
    pub key: Key,
    /// The segments that the judgment read, earliest first.
    pub chords: Vec<CadenceChord>,
    /// Other cadences that the same key reading may be heard to make in place of this one, which the
    /// rules rank below it: the half cadence that the dominant of an authentic cadence may have made.
    pub alternatives: Vec<Judgment>,
}

/// A segment that a judgment read, with the part it plays in the cadence.
#[derive(Clone, Copy, Debug)]
pub struct CadenceChord {
    pub role: Role,
    pub segment: KeySegment,
}

/// The part a segment plays in a cadence.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// The chord before the dominant, or before a half cadence's arrival or six-four.
    /// It is often a pre-dominant, but the detector does not require one.
    Preceding,
    /// The tonic six-four that delays a half cadence's dominant.
    CadentialSixFour,
    /// The penultimate dominant of an authentic or deceptive cadence.
    Dominant,
    /// A chord over a passing bass between the dominant, or its six-four, and the arrival: a dominant of
    /// the submediant before a deceptive cadence, or a dominant over the fourth degree before an evaded one.
    Passing,
    /// The final chord, on which the cadence arrives.
    Arrival,
    /// The root-position tonic triad to which tones held over the arrival's tonic bass resolve.
    Resolution,
    /// The tonic after a half cadence's dominant on which earlier music returns, beginning the next phrase.
    Beginning,
}

impl Judgment {
    /// Builds a judgment from the segments read for each role, leaving out roles with no segment.
    pub fn new(kind: CadenceKind, key: Key, read: &[(Role, Option<&KeySegment>)]) -> Judgment {
        let chord = |&(role, segment): &(Role, Option<&KeySegment>)| {
            segment.map(|&segment| CadenceChord { role, segment })
        };
        Judgment { kind, key, chords: read.iter().filter_map(chord).collect(), alternatives: vec![] }
    }

    /// Returns the segment on which the cadence arrives.
    pub fn arrival(&self) -> &KeySegment {
        self.chord(Role::Arrival).expect("a judgment reads its arrival")
    }

    /// Returns the segment that plays `role`, if the judgment read one.
    pub fn chord(&self, role: Role) -> Option<&KeySegment> {
        self.chords.iter().find(|chord| chord.role == role).map(|chord| &chord.segment)
    }

    pub fn cadence(&self) -> Cadence {
        Cadence { slice: self.arrival().heard.start as usize, kind: self.kind, key: self.key }
    }
}
