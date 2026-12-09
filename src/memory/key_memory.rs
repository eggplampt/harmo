//! What one interpretation remembers of how it heard the music: the key it holds,
//! and the items it has heard whose completion it has not heard yet.
//!
//! The memory is formed as each segment closes and is stored where the next segment begins,
//! so the slices that continue a segment share it. Only what is final once a segment closes,
//! such as its bass, goes into it.

use super::kind::MemoryKind;
use crate::engine::model::KeySegment;
use crate::engine::rule::Citation;
use crate::rules::sources::{CAPLIN_2024, KOSTKA_PAYNE_ALMEN_2023};
use crate::score::slicing::Slice;
use crate::theory::chord::Quality;
use crate::theory::key::Key;

pub const KEY_HELD: MemoryKind = MemoryKind {
    id: "memory.key_held",
    summary: "The key an interpretation holds: where its area began, how long the area has lasted, \
              whether its tonic chord has sounded, the cadences heard in it (a root-position V–I, \
              kept at the metric level of the tonic's arrival, or a cadential six-four resolving to \
              V), whether the area opened the piece, the key before it and the home key heard at \
              the opening. It lasts until another key replaces it; the home key lasts the whole piece.",
    citations: &[
        Citation {
            source: CAPLIN_2024,
            locator: "p. 23 (the role of a cadential progression is to confirm a tonal center)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 299 (a cadential six-four or V in the new key, and the time spent in it, as evidence of a modulation)",
        },
    ],
    params: &[],
};

pub const OPEN_ITEMS: MemoryKind = MemoryKind {
    id: "memory.open_items",
    summary: "Chords heard whose completion has not been heard yet: a root-position dominant waiting \
              for its tonic, and a cadential six-four waiting for its dominant. An item closes with \
              the next chord, which either completes it or is heard instead of its completion.",
    citations: &[Citation {
        source: KOSTKA_PAYNE_ALMEN_2023,
        locator: "pp. 95–98 (V–I as an authentic cadence; the cadential six-four resolving to V)",
    }],
    params: &[],
};

/// The key area that an interpretation holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyHeld {
    pub key: Key,
    /// The first slice of the area.
    pub start: u32,
    /// The summed duration of the area's segments remembered, in quarter notes.
    pub heard: f64,
    /// Whether the key's tonic chord sounded in the area, in any inversion.
    pub tonic_heard: bool,
    /// The authentic cadence of the area whose tonic arrived at the strongest metric level,
    /// the first of any that tie.
    pub cadence: Option<Arrival>,
    /// The first slice of the dominant that resolved a cadential six-four in the area, if one did.
    pub six_four: Option<u32>,
    /// Whether the area began with the piece.
    pub opens_piece: bool,
    /// The key of the area before, if any.
    pub before: Option<Key>,
    /// The key of the first area of the piece.
    pub home: Key,
}

/// Where a cadential chord arrived: its first slice and that slice's metric level.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arrival {
    pub at: u32,
    pub level: u8,
}

/// The chords heard whose completion has not been heard, each by its first slice.
/// Both belong to the key held.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OpenItems {
    /// A root-position dominant, whose tonic in root position would complete an authentic cadence.
    pub dominant: Option<u32>,
    /// A tonic six-four, whose dominant would complete a cadential six-four.
    pub six_four: Option<u32>,
}

/// How a key area was confirmed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Confirmation {
    /// A phrase ended within the area.
    PhraseEnding,
    /// An authentic cadence, whose tonic arrived at the slice given.
    AuthenticCadence(u32),
    /// A cadential six-four, whose dominant arrived at the slice given.
    CadentialSixFour(u32),
}

/// What one interpretation remembers at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeyMemory {
    pub held: KeyHeld,
    pub open: OpenItems,
}

impl KeyMemory {
    /// Returns what is remembered as the piece's first segment opens: its key, held from its start.
    pub fn opening(segment: &KeySegment) -> KeyMemory {
        let key = segment.function.key;
        let held = KeyHeld::begun(key, segment.heard.start, None, key);
        KeyMemory { held, open: OpenItems::default() }
    }

    /// Returns what is remembered once a segment heard in the key held closes,
    /// given this memory as the segment opened.
    pub fn after(&self, segment: &KeySegment, slices: &[Slice]) -> KeyMemory {
        let mut held = self.held;
        held.heard += segment.heard.duration;
        held.tonic_heard |= is_tonic(segment);
        match self.open.completed_by(segment, slices) {
            Some(Completion::AuthenticCadence(arrival)) => {
                if held.cadence.is_none_or(|strongest| arrival.level > strongest.level) {
                    held.cadence = Some(arrival);
                }
            }
            Some(Completion::CadentialSixFour(at)) => held.six_four = held.six_four.or(Some(at)),
            None => {}
        }
        KeyMemory { held, open: OpenItems::left_by(segment) }
    }

    /// Returns what is remembered as a segment in `key` opens on slice `start`, after this memory:
    /// the same memory if the key is held, or else a new area in `key`.
    pub fn entering(&self, key: Key, start: u32) -> KeyMemory {
        if key == self.held.key {
            return *self;
        }
        let held = KeyHeld::begun(key, start, Some(self.held.key), self.held.home);
        KeyMemory { held, open: OpenItems::default() }
    }
}

impl KeyHeld {
    fn begun(key: Key, start: u32, before: Option<Key>, home: Key) -> KeyHeld {
        let (heard, tonic_heard, cadence, six_four) = (0.0, false, None, None);
        let opens_piece = before.is_none();
        KeyHeld { key, start, heard, tonic_heard, cadence, six_four, opens_piece, before, home }
    }

    /// Returns what confirmed the area by the given slice, if anything did: a phrase ending since
    /// it began, a cadential six-four, or an authentic cadence whose tonic arrived at `strong_beat`
    /// or a stronger metric level.
    pub fn confirmation(&self, slices: &[Slice], slice: &Slice, strong_beat: u8) -> Option<Confirmation> {
        let start = slices.get(self.start as usize);
        if start.is_some_and(|start| start.phrase != slice.phrase) {
            return Some(Confirmation::PhraseEnding);
        }
        if let Some(arrival) = self.cadence.filter(|arrival| arrival.level >= strong_beat) {
            return Some(Confirmation::AuthenticCadence(arrival.at));
        }
        self.six_four.map(Confirmation::CadentialSixFour)
    }
}

/// A cadence that a segment completes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Completion {
    AuthenticCadence(Arrival),
    CadentialSixFour(u32),
}

impl Completion {
    /// Reports whether the cadence confirms the key, its tonic arriving at `strong_beat`
    /// or a stronger metric level if it is authentic.
    pub fn confirms(&self, strong_beat: u8) -> bool {
        match self {
            Completion::AuthenticCadence(arrival) => arrival.level >= strong_beat,
            Completion::CadentialSixFour(_) => true,
        }
    }
}

impl OpenItems {
    /// Returns the cadence that a segment completes, if any.
    pub fn completed_by(&self, segment: &KeySegment, slices: &[Slice]) -> Option<Completion> {
        let start = segment.heard.start;
        if self.dominant.is_some() && is_tonic(segment) && is_in_root_position(segment) {
            let level = slices.get(start as usize)?.metric_level;
            return Some(Completion::AuthenticCadence(Arrival { at: start, level }));
        }
        (self.six_four.is_some() && is_dominant(segment)).then_some(Completion::CadentialSixFour(start))
    }

    /// Returns the items that a segment leaves open.
    fn left_by(segment: &KeySegment) -> OpenItems {
        let start = segment.heard.start;
        OpenItems {
            dominant: (is_dominant(segment) && is_in_root_position(segment)).then_some(start),
            six_four: is_tonic_six_four(segment).then_some(start),
        }
    }
}

/// Reports whether the segment is the tonic chord of its key, in any inversion.
pub fn is_tonic(segment: &KeySegment) -> bool {
    let (chord, function) = (segment.heard.chord, segment.function);
    function.tonicized.is_none() && chord.root == function.key.tonic
}

fn is_tonic_six_four(segment: &KeySegment) -> bool {
    let key = segment.function.key;
    is_tonic(segment) && segment.heard.bass_tpc() == key.tonic + 1
}

fn is_dominant(segment: &KeySegment) -> bool {
    let (chord, function) = (segment.heard.chord, segment.function);
    function.tonicized.is_none()
        && chord.root == function.key.tonic + 1
        && matches!(chord.quality, Quality::Major | Quality::DominantSeventh)
}

fn is_in_root_position(segment: &KeySegment) -> bool {
    segment.heard.bass_tpc() == segment.heard.chord.root
}

#[cfg(test)]
#[path = "key_memory_tests.rs"]
mod tests;
