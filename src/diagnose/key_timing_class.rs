//! Classes a run of wrong-key frames by where the first-ranked reading's key stands
//! relative to the main analyst's key areas.

use super::key_areas::KeyArea;
use crate::theory::key::Key;

/// A run covering at least this share of the analyst's area counts as wrong throughout it.
pub const THROUGHOUT: f64 = 0.75;

/// The classes, in the order of precedence in which a run is tested against them.
pub const CLASS_NAMES: [&str; 7] = [
    "surrounding key",
    "late",
    "early",
    "expert tonicizes, engine modulates",
    "engine tonicizes, expert modulates",
    "wrong throughout",
    "other",
];

/// What is known about one run of wrong-key frames.
pub struct RunFacts {
    pub start: usize,
    pub end: usize,
    /// The analyst's areas, and the index of the one holding the run.
    pub area: usize,
    pub engine_key: Key,
    /// Whether the analyst applies a chord in the run to the engine's key.
    pub expert_tonicizes: bool,
    /// Whether the reading ranked first at the end applies a chord in the run to the analyst's key.
    pub engine_tonicizes: bool,
}

/// Returns the name of the run's class, the first in `CLASS_NAMES` that fits:
/// - surrounding key: the engine's key is the analyst's key both before and after the area;
/// - late: the engine's key is the analyst's key before the area;
/// - early: the engine's key is the analyst's key after the area;
/// - the two kinds of tonicization against modulation;
/// - wrong throughout: the run covers at least three quarters of the area;
/// - other.
pub fn classify(areas: &[KeyArea], facts: &RunFacts) -> &'static str {
    let area = areas[facts.area];
    let key_of = |index: Option<usize>| index.and_then(|i| areas.get(i)).map(|a| a.key);
    let is_previous = key_of(facts.area.checked_sub(1)) == Some(facts.engine_key);
    let is_next = key_of(Some(facts.area + 1)) == Some(facts.engine_key);
    let share = (facts.end - facts.start) as f64 / (area.end - area.start) as f64;
    let fits = [
        is_previous && is_next,
        is_previous,
        is_next,
        facts.expert_tonicizes,
        facts.engine_tonicizes,
        share >= THROUGHOUT,
        true,
    ];
    CLASS_NAMES[fits.iter().position(|&f| f).expect("the last class always fits")]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(name: &str) -> Key {
        Key::parse(name, "major").unwrap()
    }

    /// Areas in C, then G from frame 10 to 20, then the given key.
    fn areas(last: &str) -> Vec<KeyArea> {
        vec![
            KeyArea { start: 0, end: 10, key: key("C") },
            KeyArea { start: 10, end: 20, key: key("G") },
            KeyArea { start: 20, end: 30, key: key(last) },
        ]
    }

    fn facts(engine: &str, (start, end): (usize, usize)) -> RunFacts {
        let engine_key = key(engine);
        RunFacts { start, end, area: 1, engine_key, expert_tonicizes: false, engine_tonicizes: false }
    }

    #[test]
    fn the_previous_key_is_late() {
        assert_eq!(classify(&areas("D"), &facts("C", (10, 14))), "late");
    }

    #[test]
    fn the_next_key_is_early() {
        assert_eq!(classify(&areas("D"), &facts("D", (16, 20))), "early");
    }

    #[test]
    fn the_key_on_both_sides_is_the_surrounding_key() {
        assert_eq!(classify(&areas("C"), &facts("C", (10, 20))), "surrounding key");
    }

    #[test]
    fn a_tonicized_engine_key_is_expert_tonicizing() {
        let facts = RunFacts { expert_tonicizes: true, ..facts("A", (12, 14)) };
        assert_eq!(classify(&areas("D"), &facts), "expert tonicizes, engine modulates");
    }

    #[test]
    fn an_unrelated_key_over_most_of_the_area_is_wrong_throughout() {
        assert_eq!(classify(&areas("D"), &facts("E", (11, 19))), "wrong throughout");
    }

    #[test]
    fn an_unrelated_key_over_part_of_the_area_is_other() {
        assert_eq!(classify(&areas("D"), &facts("E", (12, 14))), "other");
    }
}
