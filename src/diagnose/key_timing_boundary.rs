//! Where the first-ranked reading's change of key lands against the main analyst's,
//! for runs that are late or early against it.
//!
//! The reading ranked first at the end is traced back from the end of the piece,
//! so it may take the analyst's new key and still place the change too late or too early.

use super::key_areas::KeyArea;
use crate::bench::frames::FRAME;
use crate::theory::key::Key;
use crate::theory::label::Label;
use serde::Serialize;

/// The first-ranked reading's key at a frame.
type KeyAt<'a> = &'a dyn Fn(usize) -> Option<Key>;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Placement {
    /// The frame of the analyst's change of key that the run is late or early against.
    pub boundary: usize,
    /// For late runs, the quarter notes from the analyst's change to the run's end;
    /// for early runs, from the run's start to the analyst's change. Also in bars.
    pub distance: f64,
    pub distance_bars: f64,
    /// For late runs, whether the reading ranked first at the end holds the old key from the analyst's change to the run.
    pub touches_boundary: bool,
    pub outcome: &'static str,
    /// For late runs, the first-ranked reading's first frame in the analyst's new key after the run;
    /// for early runs, the start of the first-ranked reading's stretch in the next key that holds the run.
    /// In quarter notes from the analyst's change (negative before it), if any, and in bars.
    pub offset: Option<f64>,
    pub offset_bars: Option<f64>,
}

/// Finds where the reading ranked first at the end changes key, for runs of class "late" or "early" in area `index`.
pub fn place_boundary(
    top: &[Option<Label>],
    areas: &[KeyArea],
    (index, class): (usize, &str),
    (start, end): (usize, usize),
) -> Option<Placement> {
    let key_at = |frame: usize| top.get(frame).copied().flatten().map(|l| l.key);
    let area = areas[index];
    match class {
        "late" => Some(place_late(&key_at, area, areas[index - 1].key, (start, end))),
        "early" => Some(place_early(&key_at, area, areas[index + 1].key, start)),
        _ => None,
    }
}

fn place_late(key_at: KeyAt, area: KeyArea, old: Key, (start, end): (usize, usize)) -> Placement {
    let is_old = |f: usize| key_at(f).is_none_or(|k| k == old);
    let leaves = (end..area.end).find(|&f| !is_old(f));
    let enters = (end..area.end).find(|&f| key_at(f) == Some(area.key));
    let outcome = match (enters, leaves) {
        (None, _) => "never takes the new key in the area",
        (Some(e), Some(l)) if e == l => "takes the new key next",
        _ => "takes the new key after another",
    };
    Placement {
        boundary: area.start,
        distance: (end - area.start) as f64 * FRAME,
        distance_bars: 0.0,
        touches_boundary: (area.start..start).all(is_old),
        outcome,
        offset: enters.map(|e| (e as f64 - area.start as f64) * FRAME),
        offset_bars: None,
    }
}

fn place_early(key_at: KeyAt, area: KeyArea, next: Key, start: usize) -> Placement {
    let is_next = |f: usize| key_at(f) == Some(next);
    let begins = (0..start).rev().find(|&f| !is_next(f)).map_or(0, |f| f + 1);
    let holds = (start..area.end).all(is_next) && key_at(area.end).is_none_or(|k| k == next);
    Placement {
        boundary: area.end,
        distance: (area.end - start) as f64 * FRAME,
        distance_bars: 0.0,
        touches_boundary: holds,
        outcome: if holds {
            "holds the next key into its area"
        } else {
            "leaves the next key before its area"
        },
        offset: Some((begins as f64 - area.end as f64) * FRAME),
        offset_bars: None,
    }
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
        keys.chars().map(label).collect()
    }

    fn place(expert: &str, top: &str, class: &str, run: (usize, usize)) -> Placement {
        let areas = super::super::key_areas::key_areas(&frames(expert));
        let index = super::super::key_areas::area_index(&areas, run.0).unwrap();
        place_boundary(&frames(top), &areas, (index, class), run).unwrap()
    }

    #[test]
    fn a_late_change_to_the_new_key_is_placed_after_the_analysts() {
        assert_eq!(place("CCGGGG", "CCCCGG", "late", (2, 4)).offset, Some(2.0 * FRAME));
    }

    #[test]
    fn a_late_run_that_never_reaches_the_new_key_says_so() {
        let outcome = place("CCGGGGDD", "CCCCAADD", "late", (2, 4)).outcome;
        assert_eq!(outcome, "never takes the new key in the area");
    }

    #[test]
    fn an_early_change_is_placed_before_the_analysts() {
        assert_eq!(place("CCCCGG", "CCGGGG", "early", (2, 4)).offset, Some(-2.0 * FRAME));
    }

    #[test]
    fn an_early_excursion_that_returns_is_not_held() {
        assert!(!place("CCCCCGG", "CGGCCGG", "early", (1, 3)).touches_boundary);
    }
}
