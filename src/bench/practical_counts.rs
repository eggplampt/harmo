//! Counts of frames by practical verdict, for the final reading and for the reading at several delays.

use super::practical::{CATEGORIES, Category, KINDS, Kind};
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize};

/// The delays, in quarter notes, at which the reading at the time is judged.
/// The third is the standard delay of the other figures at the time.
pub const DELAYS: [f64; 5] = [0.0, 1.0, 2.0, 4.0, 8.0];

/// Frames of each of `KINDS`.
pub type KindCounts = [u64; KINDS.len()];

/// Frames of each of `CATEGORIES`.
pub type CategoryCounts = [u64; CATEGORIES.len()];

/// The verdicts on one frame: against the main expert alone, and the best against any expert.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FrameKinds {
    pub main: Kind,
    pub any: Kind,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PracticalCounts {
    /// Frames that the main expert labels.
    pub frames: u64,
    /// The final reading against the main expert alone.
    #[serde(deserialize_with = "kind_counts")]
    pub main: KindCounts,
    /// The final reading against every expert of the piece, each frame taking its best verdict.
    #[serde(deserialize_with = "kind_counts")]
    pub any: KindCounts,
    /// Of `any`, the frames where an expert's reading or an equivalent of it is among those offered.
    #[serde(deserialize_with = "kind_counts")]
    pub offered: KindCounts,
    /// The reading at the time against every expert, at each of `DELAYS`.
    #[serde(deserialize_with = "kind_counts_by_delay")]
    pub at_time: [KindCounts; DELAYS.len()],
    /// The readings offered at each frame, the frame taking the best verdict among them.
    #[serde(deserialize_with = "kind_counts")]
    pub offered_best: KindCounts,
    /// The readings offered, summed over the frames.
    pub offered_readings: u64,
    /// The readings offered after the first, each counted at each frame by its own verdict.
    #[serde(deserialize_with = "kind_counts")]
    pub alternatives: KindCounts,
    /// Frames that the main expert and a second expert both label.
    pub peer_frames: u64,
    /// The second expert's labels on those frames, judged against the main expert's as a reading is.
    #[serde(deserialize_with = "kind_counts")]
    pub peer: KindCounts,
    /// The key alone of the final reading, by category, against every expert, each frame taking its best.
    #[serde(default)]
    pub key: CategoryCounts,
}

impl PracticalCounts {
    /// Adds a frame of the final reading, and whether an expert's reading is offered there.
    pub fn add_final(&mut self, kinds: FrameKinds, is_offered: bool) {
        self.frames += 1;
        self.main[kinds.main.index()] += 1;
        self.any[kinds.any.index()] += 1;
        self.offered[kinds.any.index()] += is_offered as u64;
    }

    /// Adds a frame of the reading at the time at the delay with the given index.
    pub fn add_at_time(&mut self, delay: usize, kinds: FrameKinds) {
        self.at_time[delay][kinds.any.index()] += 1;
    }

    /// Adds a frame's offered readings by their verdicts, the first reading first.
    /// A frame where nothing is offered counts as one without a label.
    pub fn add_offered(&mut self, kinds: &[Kind]) {
        let best = kinds.iter().copied().min_by_key(|kind| kind.category()).unwrap_or(Kind::Unread);
        self.offered_best[best.index()] += 1;
        self.offered_readings += kinds.len() as u64;
        for kind in kinds.iter().skip(1) {
            self.alternatives[kind.index()] += 1;
        }
    }

    /// Adds a frame of the second expert's labels, judged against the main expert's.
    pub fn add_peer(&mut self, kinds: FrameKinds) {
        self.peer_frames += 1;
        self.peer[kinds.main.index()] += 1;
    }

    /// Adds the category of the key alone of a frame of the final reading.
    pub fn add_key(&mut self, category: Category) {
        self.key[category as usize] += 1;
    }

    pub fn merge(&mut self, other: &PracticalCounts) {
        self.frames += other.frames;
        for (count, extra) in self.key.iter_mut().zip(&other.key) {
            *count += extra;
        }
        self.peer_frames += other.peer_frames;
        add(&mut self.peer, &other.peer);
        add(&mut self.main, &other.main);
        add(&mut self.any, &other.any);
        add(&mut self.offered, &other.offered);
        add(&mut self.offered_best, &other.offered_best);
        add(&mut self.alternatives, &other.alternatives);
        self.offered_readings += other.offered_readings;
        for (mine, theirs) in self.at_time.iter_mut().zip(&other.at_time) {
            add(mine, theirs);
        }
    }
}

/// Sums the frames of each kind into the four categories.
pub fn by_category(kinds: &KindCounts) -> CategoryCounts {
    let mut categories = [0; CATEGORIES.len()];
    for (kind, frames) in KINDS.iter().zip(kinds) {
        categories[kind.category() as usize] += frames;
    }
    categories
}

/// Reads the frames of each kind as saved by this version, or by one from before `Kind::AlternativeNumeral`.
fn kind_counts<'de, D: Deserializer<'de>>(deserializer: D) -> Result<KindCounts, D::Error> {
    upgraded(Vec::deserialize(deserializer)?).map_err(D::Error::custom)
}

/// Reads the frames of each kind at each delay, as `kind_counts` reads them.
fn kind_counts_by_delay<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<[KindCounts; DELAYS.len()], D::Error> {
    let stored: Vec<Vec<u64>> = Vec::deserialize(deserializer)?;
    let counts: Vec<KindCounts> =
        stored.into_iter().map(upgraded).collect::<Result<_, _>>().map_err(D::Error::custom)?;
    counts.try_into().map_err(|_| D::Error::custom("expected the frames of each delay"))
}

/// Gives counts saved before `Kind::AlternativeNumeral` existed a zero count of it.
fn upgraded(mut stored: Vec<u64>) -> Result<KindCounts, String> {
    if stored.len() == KINDS.len() - 1 {
        stored.insert(Kind::AlternativeNumeral.index(), 0);
    }
    let found = stored.len();
    stored.try_into().map_err(|_| format!("expected {} kinds of verdict, found {found}", KINDS.len()))
}

fn add(counts: &mut KindCounts, other: &KindCounts) {
    for (count, extra) in counts.iter_mut().zip(other) {
        *count += extra;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(main: Kind, any: Kind) -> FrameKinds {
        FrameKinds { main, any }
    }

    /// One frame unexplained against the main expert and right by the second, with an expert's reading offered.
    fn counts() -> PracticalCounts {
        let mut counts = PracticalCounts::default();
        counts.add_final(kinds(Kind::UnexplainedChord, Kind::SecondExpert), true);
        counts
    }

    #[test]
    fn the_main_expert_alone_leaves_the_frame_unexplained() {
        assert_eq!(by_category(&counts().main), [0, 0, 0, 1]);
    }

    #[test]
    fn every_expert_together_counts_the_frame_as_right() {
        assert_eq!(by_category(&counts().any), [1, 0, 0, 0]);
    }

    #[test]
    fn an_offered_frame_is_counted_under_its_best_verdict() {
        assert_eq!(counts().offered[Kind::SecondExpert.index()], 1);
    }

    #[test]
    fn a_frame_takes_the_best_verdict_among_its_offered_readings() {
        let mut counts = PracticalCounts::default();
        counts.add_offered(&[Kind::UnexplainedChord, Kind::ChordBass, Kind::Equivalent]);
        assert_eq!(by_category(&counts.offered_best), [0, 1, 0, 0]);
    }

    #[test]
    fn the_readings_after_the_first_are_counted_as_alternatives() {
        let mut counts = PracticalCounts::default();
        counts.add_offered(&[Kind::Exact, Kind::ChordBass, Kind::UnexplainedKey]);
        assert_eq!(by_category(&counts.alternatives), [0, 0, 1, 1]);
    }

    #[test]
    fn a_frame_with_nothing_offered_is_unexplained() {
        let mut counts = PracticalCounts::default();
        counts.add_offered(&[]);
        assert_eq!(by_category(&counts.offered_best), [0, 0, 0, 1]);
    }

    #[test]
    fn merging_adds_the_frames() {
        let mut merged = counts();
        merged.merge(&counts());
        assert_eq!(merged.frames, 2);
    }

    #[test]
    fn a_second_experts_frame_is_counted_by_its_verdict_against_the_main_expert() {
        let mut counts = PracticalCounts::default();
        counts.add_peer(kinds(Kind::KeyPlacement, Kind::SecondExpert));
        assert_eq!(by_category(&counts.peer), [0, 0, 1, 0]);
    }

    #[test]
    fn counts_saved_before_the_alternative_numeral_kind_still_load() {
        let mut counts = counts();
        counts.alternatives[Kind::UnexplainedKey.index()] = 3;
        let mut json = serde_json::to_value(&counts).unwrap();
        let drop_new_kind = |value: &mut serde_json::Value| {
            value.as_array_mut().unwrap().remove(Kind::AlternativeNumeral.index());
        };
        for field in ["main", "any", "offered", "offered_best", "alternatives", "peer"] {
            drop_new_kind(&mut json[field]);
        }
        json["at_time"].as_array_mut().unwrap().iter_mut().for_each(drop_new_kind);
        assert_eq!(serde_json::from_value::<PracticalCounts>(json).unwrap(), counts);
    }

    #[test]
    fn a_frame_at_the_time_is_counted_at_its_delay() {
        let mut counts = PracticalCounts::default();
        counts.add_at_time(2, kinds(Kind::Exact, Kind::Exact));
        assert_eq!(by_category(&counts.at_time[2]), [1, 0, 0, 0]);
    }
}
