//! Counts of the readings offered at each moment by practical verdict: the best of them, the alternatives
//! beside the first, each judged whole and by its key and chord alone, and the order in which they are listed.

use super::practical::Category;
use super::practical_counts::CategoryCounts;
use super::practical_tally::{OfferedVerdict, PieceExperts};
use crate::theory::label::Label;
use serde::{Deserialize, Serialize};

/// The verdicts on one way of judging the readings offered: on the whole label, its key alone and its chord alone.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct LayerCounts {
    pub whole: CategoryCounts,
    pub key: CategoryCounts,
    pub chord: CategoryCounts,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct OfferedCounts {
    /// Frames that the main expert labels.
    pub frames: u64,
    /// The readings offered, summed over the frames.
    pub readings: u64,
    /// At each frame, the best category among the readings offered there, taken in each layer on its own.
    /// A frame where nothing is offered counts as unexplained.
    pub best: LayerCounts,
    /// The readings offered after the first, each counted at each frame by its own category.
    pub alternatives: LayerCounts,
    /// Every reading offered, whatever its rank, each counted at each frame by its own category.
    /// Older runs lack it.
    #[serde(default)]
    pub every: LayerCounts,
    /// Frames where an unexplained reading is listed ahead of one that is not.
    pub misordered: u64,
}

impl OfferedCounts {
    /// Adds a frame's offered readings by their verdicts, the first reading first.
    pub fn add_frame(&mut self, verdicts: &[OfferedVerdict]) {
        self.frames += 1;
        self.readings += verdicts.len() as u64;
        let layers = |v: &OfferedVerdict| [v.kind.category(), v.key, v.chord];
        let mut best = [Category::Unexplained; 3];
        for verdict in verdicts {
            best.iter_mut().zip(layers(verdict)).for_each(|(best, category)| *best = (*best).min(category));
        }
        self.best.add(best);
        verdicts.iter().skip(1).for_each(|verdict| self.alternatives.add(layers(verdict)));
        verdicts.iter().for_each(|verdict| self.every.add(layers(verdict)));
        self.misordered += is_misordered(verdicts) as u64;
    }

    pub fn merge(&mut self, other: &OfferedCounts) {
        self.frames += other.frames;
        self.readings += other.readings;
        self.best.merge(&other.best);
        self.alternatives.merge(&other.alternatives);
        self.every.merge(&other.every);
        self.misordered += other.misordered;
    }
}

impl LayerCounts {
    fn add(&mut self, [whole, key, chord]: [Category; 3]) {
        self.whole[whole as usize] += 1;
        self.key[key as usize] += 1;
        self.chord[chord as usize] += 1;
    }

    fn merge(&mut self, other: &LayerCounts) {
        for (mine, theirs) in
            [(&mut self.whole, &other.whole), (&mut self.key, &other.key), (&mut self.chord, &other.chord)]
        {
            mine.iter_mut().zip(theirs).for_each(|(count, extra)| *count += extra);
        }
    }
}

/// Reports whether an unexplained reading comes before one that is right, written differently or defensible.
fn is_misordered(verdicts: &[OfferedVerdict]) -> bool {
    let is_unexplained = |v: &OfferedVerdict| v.kind.category() == Category::Unexplained;
    let first_unexplained = verdicts.iter().position(is_unexplained);
    first_unexplained.is_some_and(|first| verdicts[first..].iter().any(|v| !is_unexplained(v)))
}

/// Counts the verdicts on the readings offered at each frame that the main expert labels.
pub fn offered_counts(experts: &PieceExperts, offered: &[Vec<Label>]) -> OfferedCounts {
    let mut counts = OfferedCounts::default();
    for (frame, verdicts) in experts.offered_verdicts(offered).iter().enumerate() {
        if experts.is_labelled(frame) {
            counts.add_frame(verdicts);
        }
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bench::practical::Kind;

    fn verdict(kind: Kind, key: Category, chord: Category) -> OfferedVerdict {
        OfferedVerdict { kind, key, chord }
    }

    const UNEXPLAINED: OfferedVerdict =
        OfferedVerdict { kind: Kind::UnexplainedChord, key: Category::Right, chord: Category::Unexplained };
    const DEFENSIBLE: OfferedVerdict =
        OfferedVerdict { kind: Kind::ChordFit, key: Category::Right, chord: Category::Defensible };

    #[test]
    fn each_layer_takes_its_own_best_reading() {
        let mut counts = OfferedCounts::default();
        counts
            .add_frame(&[verdict(Kind::UnexplainedKey, Category::Unexplained, Category::Right), DEFENSIBLE]);
        assert_eq!(counts.best, LayerCounts { whole: [0, 0, 1, 0], key: [1, 0, 0, 0], chord: [1, 0, 0, 0] });
    }

    #[test]
    fn the_readings_after_the_first_are_alternatives() {
        let mut counts = OfferedCounts::default();
        counts.add_frame(&[DEFENSIBLE, UNEXPLAINED]);
        assert_eq!(counts.alternatives.whole, [0, 0, 0, 1]);
    }

    #[test]
    fn every_reading_counts_whatever_its_rank() {
        let mut counts = OfferedCounts::default();
        counts.add_frame(&[DEFENSIBLE, UNEXPLAINED]);
        assert_eq!(counts.every.whole, [0, 0, 1, 1]);
    }

    #[test]
    fn a_frame_with_nothing_offered_is_unexplained() {
        let mut counts = OfferedCounts::default();
        counts.add_frame(&[]);
        assert_eq!(counts.best.whole, [0, 0, 0, 1]);
    }

    #[test]
    fn an_unexplained_reading_ahead_of_a_defensible_one_is_misordered() {
        assert!(is_misordered(&[UNEXPLAINED, DEFENSIBLE]));
    }

    #[test]
    fn an_unexplained_reading_after_a_defensible_one_is_in_order() {
        assert!(!is_misordered(&[DEFENSIBLE, UNEXPLAINED]));
    }
}
