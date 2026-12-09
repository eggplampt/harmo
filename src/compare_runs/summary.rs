//! Counts the frames and places where two runs differ, by group, by set of pieces and by kind of difference.

use super::Comparison;
use super::frame_effect::Group;
use super::places::Place;
use serde::Serialize;
use std::collections::{BTreeMap, HashMap};

/// Frames and places in each group, in the order of `GROUPS`.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Tally {
    /// The labelled frames that the counts are shares of.
    pub labelled: usize,
    pub frames: [usize; 4],
    pub places: [usize; 4],
}

/// The counts over all pieces compared, over each set of pieces, and over each kind of difference.
#[derive(Debug, Serialize)]
pub struct Summary {
    pub all: Tally,
    pub sets: Vec<(String, Tally)>,
    /// Each kind of difference over all pieces; a place whose changed readings are of several kinds counts under
    /// each of them.
    pub kinds: Vec<(String, Tally)>,
}

impl Tally {
    fn add(&mut self, place: &Place) {
        self.frames[place.group as usize] += place.length;
        self.places[place.group as usize] += 1;
    }

    /// Returns the share of the labelled frames, in percent.
    pub fn share(&self, frames: usize) -> f64 {
        100.0 * frames as f64 / self.labelled.max(1) as f64
    }
}

/// Counts the comparison, with the sets that each piece belongs to.
pub fn summarize(
    comparison: &Comparison,
    set_names: &[String],
    sets_of: &HashMap<String, Vec<String>>,
) -> Summary {
    let in_set = |id: &str, set: &str| sets_of.get(id).is_some_and(|sets| sets.iter().any(|s| s == set));
    let labelled = |set: Option<&str>| {
        let wanted = |id: &&String| set.is_none_or(|set| in_set(id, set));
        comparison.paired_frames.iter().filter(|(id, _)| wanted(id)).map(|(_, frames)| frames).sum()
    };
    let tally = |set: Option<&str>| {
        let mut tally = Tally { labelled: labelled(set), ..Tally::default() };
        let wanted = |place: &&Place| set.is_none_or(|set| in_set(&place.piece, set));
        comparison.places.iter().filter(wanted).for_each(|place| tally.add(place));
        tally
    };
    let sets = set_names.iter().map(|name| (name.clone(), tally(Some(name)))).filter(|(_, t)| t.labelled > 0);
    Summary { all: tally(None), sets: sets.collect(), kinds: by_kind(comparison) }
}

fn by_kind(comparison: &Comparison) -> Vec<(String, Tally)> {
    let labelled = comparison.paired_frames.values().sum();
    let mut kinds: BTreeMap<&str, Tally> = BTreeMap::new();
    for place in &comparison.places {
        for kind in &place.kinds {
            kinds.entry(kind).or_insert_with(|| Tally { labelled, ..Tally::default() }).add(place);
        }
    }
    let mut kinds: Vec<(String, Tally)> = kinds.into_iter().map(|(kind, t)| (kind.to_string(), t)).collect();
    kinds.sort_by_key(|(_, tally)| std::cmp::Reverse(tally.frames.iter().sum::<usize>()));
    kinds
}

/// The places of a group, largest first.
pub fn places_of(comparison: &Comparison, group: Group) -> Vec<&Place> {
    let mut places: Vec<&Place> = comparison.places.iter().filter(|place| place.group == group).collect();
    places
        .sort_by(|a, b| b.length.cmp(&a.length).then_with(|| (&a.piece, a.first).cmp(&(&b.piece, b.first))));
    places
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compare_runs::frame_effect::Group;

    fn place(piece: &str, length: usize, group: Group) -> Place {
        let kinds = vec!["key: relative".to_string()];
        Place {
            piece: piece.into(),
            first: 0,
            length,
            before: vec![],
            after: vec![],
            effects: vec![],
            group,
            kinds,
        }
    }

    fn comparison() -> Comparison {
        let places =
            vec![place("a", 4, Group::Helped), place("b", 8, Group::Hurt), place("a", 2, Group::Helped)];
        let paired_frames = [("a".to_string(), 100), ("b".to_string(), 100)].into();
        Comparison { places, paired_frames, unpaired_pieces: 0 }
    }

    #[test]
    fn the_frames_of_each_group_are_summed() {
        assert_eq!(summarize(&comparison(), &[], &HashMap::new()).all.frames, [6, 8, 0, 0]);
    }

    #[test]
    fn a_set_counts_only_its_own_pieces() {
        let sets_of = [("a".to_string(), vec!["s".to_string()])].into();
        let summary = summarize(&comparison(), &["s".to_string()], &sets_of);
        assert_eq!(summary.sets[0].1.places, [2, 0, 0, 0]);
    }

    #[test]
    fn the_places_of_a_group_come_largest_first() {
        let lengths: Vec<usize> = places_of(&comparison(), Group::Helped).iter().map(|p| p.length).collect();
        assert_eq!(lengths, [4, 2]);
    }
}
