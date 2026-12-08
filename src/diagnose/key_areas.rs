//! An analysis's key areas, and where two analysts place the same change of key at different times.
//!
//! A key area is a maximal stretch of frames whose labels share one local key.
//! An applied chord, such as V/V, tonicizes a key without leaving the local key,
//! so it does not end an area.

use crate::theory::key::Key;
use crate::theory::label::Label;

/// One key area: its first frame, one past its last, and its key.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KeyArea {
    pub start: usize,
    pub end: usize,
    pub key: Key,
}

/// A change of key that two analysts both make, from the same key to the same key,
/// at the frame where each makes it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Displacement {
    pub from: Key,
    pub to: Key,
    pub main: usize,
    pub peer: usize,
}

impl Displacement {
    /// The frames between the two analysts' changes, where they read different keys.
    pub fn window(self) -> std::ops::Range<usize> {
        self.main.min(self.peer)..self.main.max(self.peer)
    }
}

/// Splits labeled frames into key areas.
/// An area begins at its first labeled frame; unlabeled frames belong to the area before them.
pub fn key_areas(frames: &[Option<Label>]) -> Vec<KeyArea> {
    let mut areas: Vec<KeyArea> = Vec::new();
    for (frame, label) in frames.iter().enumerate() {
        let Some(label) = label else {
            continue;
        };
        if areas.last().is_none_or(|a| a.key != label.key) {
            if let Some(last) = areas.last_mut() {
                last.end = frame;
            }
            areas.push(KeyArea { start: frame, end: frames.len(), key: label.key });
        }
    }
    areas
}

/// Returns the index of the area that holds `frame`.
pub fn area_index(areas: &[KeyArea], frame: usize) -> Option<usize> {
    areas.iter().position(|a| (a.start..a.end).contains(&frame))
}

/// Pairs each change of key of the main analyst with the peer's nearest change between the same two keys,
/// looking no further than the main analyst's areas on either side of the change.
pub fn displacements(main: &[KeyArea], peer: &[KeyArea]) -> Vec<Displacement> {
    let mut found = Vec::new();
    for pair in main.windows(2) {
        let (before, after) = (pair[0], pair[1]);
        let same_change = |p: &&[KeyArea]| p[0].key == before.key && p[1].key == after.key;
        let within = |p: &&[KeyArea]| (before.start..after.end).contains(&p[1].start);
        let nearest = peer
            .windows(2)
            .filter(same_change)
            .filter(within)
            .min_by_key(|p| p[1].start.abs_diff(after.start));
        if let Some(p) = nearest {
            found.push(Displacement { from: before.key, to: after.key, main: after.start, peer: p[1].start });
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theory::chord::{Chord, Quality};

    fn frames(keys: &str) -> Vec<Option<Label>> {
        let label = |c: char| {
            let key = Key::parse(&c.to_string(), "major")?;
            Some(Label::new(key, None, Chord::new(key.tonic, Quality::Major), key.tonic))
        };
        keys.chars().map(|c| if c == '-' { None } else { label(c) }).collect()
    }

    #[test]
    fn areas_split_where_the_key_changes() {
        let starts: Vec<usize> = key_areas(&frames("CCGGGC")).iter().map(|a| a.start).collect();
        assert_eq!(starts, vec![0, 2, 5]);
    }

    #[test]
    fn unlabeled_frames_belong_to_the_area_before() {
        assert_eq!(key_areas(&frames("CC--G"))[0].end, 4);
    }

    #[test]
    fn a_frame_is_found_in_its_area() {
        assert_eq!(area_index(&key_areas(&frames("CCGGGC")), 3), Some(1));
    }

    #[test]
    fn a_later_change_by_the_peer_is_displaced() {
        let found = displacements(&key_areas(&frames("CCGGGG")), &key_areas(&frames("CCCCGG")));
        assert_eq!(found[0].window(), 2..4);
    }

    #[test]
    fn a_change_to_another_key_is_not_paired() {
        assert!(displacements(&key_areas(&frames("CCGGGG")), &key_areas(&frames("CCDDDD"))).is_empty());
    }

    #[test]
    fn a_change_beyond_the_neighbouring_areas_is_not_paired() {
        let found = displacements(&key_areas(&frames("CGGCCCGG")), &key_areas(&frames("CCCCCCGG")));
        assert!(found.iter().all(|d| d.main != 1));
    }
}
