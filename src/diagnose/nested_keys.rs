//! The keys a reading implies at each frame once one of its regions is written at another depth:
//! a run of chords applied to one key written as a change into that key,
//! or a key area written as applied chords in the key around it.
//!
//! A reading that held a home key, a region inside it and an applied chord inside that
//! could offer either notation. This reads a finished reading and adds nothing to any score.

use crate::bench::equivalence_tonicization::tonicized_keys;
use crate::bench::frames::LabelRuns;
use crate::diagnose::key_areas::{KeyArea, key_areas};
use crate::theory::key::Key;
use crate::theory::label::Label;
use crate::tonicization::{Notation, turns};

/// How far a reading's regions may be rewritten, from the narrowest scope to the widest.
pub const SCOPES: [&str; 3] = ["as an equivalence", "returning area", "any area"];

/// For each frame, the keys of `SCOPES` other than the frame's own key that a rewrite yields.
pub type RewrittenKeys = [Vec<Vec<Key>>; 3];

/// Returns the keys that each scope of rewriting yields at each frame:
/// - **as an equivalence:** the rewrites that the tonicization equivalence credits: chords applied to a key,
///   as that key, and a brief, unconfirmed area that returns at once to the key before it, as that key;
/// - **returning area:** chords applied to a key, and any area that returns to the key before it;
/// - **any area:** chords applied to a key, and any area, as the key before it or the key after it.
pub fn rewritten_keys(labels: &[Option<Label>]) -> RewrittenKeys {
    let runs = LabelRuns::new(labels);
    let applied = tonicized_keys(labels, &runs);
    let eq = turns(labels).into_iter().map(|turn| turn.map(eq_rewrite).into_iter().collect()).collect();
    let mut returning = vec![Vec::new(); labels.len()];
    let mut any = vec![Vec::new(); labels.len()];
    let areas = key_areas(labels);
    for (index, area) in areas.iter().enumerate() {
        let (before, after) = neighbours(&areas, index);
        for frame in area.start..area.end {
            let applied = applied[runs.of[frame] as usize];
            returning[frame] = distinct(*area, [applied, before.filter(|&b| Some(b) == after)]);
            any[frame] = distinct(*area, [applied, before, after]);
        }
    }
    [eq, returning, any]
}

fn eq_rewrite((home, key, notation): (Key, Key, Notation)) -> Key {
    match notation {
        Notation::AppliedChords => key,
        Notation::BriefKeyArea => home,
    }
}

fn neighbours(areas: &[KeyArea], index: usize) -> (Option<Key>, Option<Key>) {
    let before = index.checked_sub(1).map(|i| areas[i].key);
    (before, areas.get(index + 1).map(|a| a.key))
}

/// Returns the given keys that differ from the area's key, each once.
fn distinct<const N: usize>(area: KeyArea, keys: [Option<Key>; N]) -> Vec<Key> {
    let mut found: Vec<Key> = Vec::new();
    for key in keys.into_iter().flatten().filter(|&k| k != area.key) {
        if !found.contains(&key) {
            found.push(key);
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
        keys.chars().map(label).collect()
    }

    fn key(name: &str) -> Key {
        Key::parse(name, "major").unwrap()
    }

    #[test]
    fn a_returning_area_is_rewritten_as_the_key_around_it() {
        assert_eq!(rewritten_keys(&frames("CCGGCC"))[1][2], vec![key("C")]);
    }

    #[test]
    fn an_area_that_moves_on_is_not_a_returning_area() {
        assert!(rewritten_keys(&frames("CCGGDD"))[1][2].is_empty());
    }

    #[test]
    fn any_area_is_rewritten_as_either_neighbour() {
        assert_eq!(rewritten_keys(&frames("CCGGDD"))[2][2], vec![key("C"), key("D")]);
    }

    #[test]
    fn an_applied_chord_is_rewritten_as_the_key_it_tonicizes() {
        let c = key("C");
        let chord = Chord::new(c.tonic + 2, Quality::Major);
        let applied = Some(Label::new(c, Some(key("G")), chord, chord.root));
        assert_eq!(rewritten_keys(&[applied])[0][0], vec![key("G")]);
    }
}
