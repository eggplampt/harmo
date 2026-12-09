//! Scores the engine as one more analyst of a piece that has two analyses.
//!
//! Two analysts who agree with each other at some rate set the rate at which a further analyst
//! of the same standing would agree with either of them, whatever makes them differ.
//! The engine's first-ranked reading is compared with each analyst in turn and its rates set beside theirs.
//! Where the engine departs from one analyst, the other analyst shows whether an expert reads
//! the music the engine's way, and the kinds of departure can be compared with the analysts' own.
//! Nothing here reads the engine's scores or rules, and no other figure depends on it.

use super::bootstrap::Interval;
use super::metrics::{EquivalentMatches, is_rn_match};
use super::peer_departures::{DepartureCounts, KINDS, departure_kind};
use crate::theory::label::Label;
use serde::{Deserialize, Serialize};

/// The measures under which labels are compared: full, then full eq.
pub const PEER_MEASURES: [&str; 2] = ["full", "full eq"];

const FULL_EQ: usize = 1;

/// Frame counts over every pair of analysts.
#[derive(Clone, Debug, Default, Serialize)]
pub struct PeerCounts {
    pub frames: u64,
    /// The matches under each of `PEER_MEASURES`.
    pub matches: [PeerMatches; 2],
    /// The departures under full eq, for each of `KINDS`.
    pub departures: [DepartureCounts; KINDS.len()],
}

/// How often the three readings of a frame match one another under one measure.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct PeerMatches {
    pub analysts: u64,
    pub engine_first: u64,
    pub engine_second: u64,
    pub engine_either: u64,
    pub all: u64,
}

/// Whether the readings of one frame match, pair by pair.
#[derive(Clone, Copy)]
struct FrameMatches {
    analysts: bool,
    engine_first: bool,
    engine_second: bool,
}

impl PeerMatches {
    fn add(&mut self, frame: FrameMatches) {
        self.analysts += frame.analysts as u64;
        self.engine_first += frame.engine_first as u64;
        self.engine_second += frame.engine_second as u64;
        self.engine_either += (frame.engine_first || frame.engine_second) as u64;
        self.all += (frame.analysts && frame.engine_first && frame.engine_second) as u64;
    }

    fn merge(&mut self, other: &PeerMatches) {
        self.analysts += other.analysts;
        self.engine_first += other.engine_first;
        self.engine_second += other.engine_second;
        self.engine_either += other.engine_either;
        self.all += other.all;
    }

    fn rates(&self, frames: u64) -> PeerRates {
        let rate = |count: u64| if frames == 0 { 0.0 } else { count as f64 / frames as f64 };
        PeerRates {
            analysts: rate(self.analysts),
            engine_first: rate(self.engine_first),
            engine_second: rate(self.engine_second),
            engine_either: rate(self.engine_either),
            all: rate(self.all),
        }
    }
}

impl PeerCounts {
    /// Adds a frame, given the reading ranked first at the end, the two analysts' labels
    /// and how the three match under full eq.
    pub fn add_frame(&mut self, top: Option<&Label>, analysts: (&Label, &Label), eq: EquivalentMatches) {
        let (first, second) = analysts;
        self.frames += 1;
        let exact = FrameMatches {
            analysts: is_rn_match(first, second),
            engine_first: top.is_some_and(|t| is_rn_match(t, first)),
            engine_second: top.is_some_and(|t| is_rn_match(t, second)),
        };
        let equivalent =
            FrameMatches { analysts: eq.analysts, engine_first: eq.top_first, engine_second: eq.top_second };
        self.matches[0].add(exact);
        self.matches[FULL_EQ].add(equivalent);
        self.add_departures(top, analysts, equivalent);
    }

    /// Counts each reading's departure from each analyst's label, under full eq.
    fn add_departures(&mut self, top: Option<&Label>, (first, second): (&Label, &Label), eq: FrameMatches) {
        let engine =
            [(first, eq.engine_first, eq.engine_second), (second, eq.engine_second, eq.engine_first)];
        for (reference, matches, matches_other) in engine {
            if !matches {
                let counts = &mut self.departures[departure_kind(reference, top)];
                counts.engine += 1;
                counts.engine_shared += matches_other as u64;
            }
        }
        if !eq.analysts {
            self.departures[departure_kind(first, Some(second))].analysts += 1;
            self.departures[departure_kind(second, Some(first))].analysts += 1;
        }
    }

    pub fn merge(&mut self, other: &PeerCounts) {
        self.frames += other.frames;
        for (mine, theirs) in self.matches.iter_mut().zip(&other.matches) {
            mine.merge(theirs);
        }
        for (mine, theirs) in self.departures.iter_mut().zip(&other.departures) {
            mine.merge(theirs);
        }
    }

    pub fn summary(&self) -> PeerSummary {
        // Each frame is compared with each of its two analysts, so departures are out of twice the frames.
        let comparisons = (2 * self.frames).max(1) as f64;
        let row = |(name, counts): (&&str, &DepartureCounts)| DepartureRates {
            kind: name.to_string(),
            engine: counts.engine as f64 / comparisons,
            analysts: counts.analysts as f64 / comparisons,
            engine_shared: counts.engine_shared as f64 / comparisons,
            ratio_interval: None,
        };
        PeerSummary {
            frames: self.frames,
            rates: self.matches.iter().map(|m| m.rates(self.frames)).collect(),
            departures: KINDS.iter().zip(&self.departures).map(row).collect(),
        }
    }
}

/// The rates of `PeerCounts`: under each of `PEER_MEASURES`, and the departures under full eq by kind.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PeerSummary {
    pub frames: u64,
    pub rates: Vec<PeerRates>,
    pub departures: Vec<DepartureRates>,
}

/// How often the readings match under one measure, as shares of the frames.
#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct PeerRates {
    /// The two analysts match each other.
    pub analysts: f64,
    pub engine_first: f64,
    pub engine_second: f64,
    /// The engine matches at least one analyst.
    pub engine_either: f64,
    /// All three match.
    pub all: f64,
}

impl PeerRates {
    /// Returns how often the engine matches an analyst, averaged over the two.
    pub fn engine(&self) -> f64 {
        (self.engine_first + self.engine_second) / 2.0
    }

    /// Returns how far the engine's agreement with an analyst falls below the analysts' with each other.
    pub fn gap(&self) -> f64 {
        self.analysts - self.engine()
    }

    /// Returns how often all three would match if each matched one ideal analysis
    /// at its own rate and independently of the others, and two matched only through it.
    /// The three rates of matching the ideal multiply to the square root of the product
    /// of the three pairwise rates.
    pub fn all_if_independent(&self) -> f64 {
        (self.analysts * self.engine_first * self.engine_second).sqrt()
    }
}

/// One kind of departure under full eq, as shares of the comparisons of a reading with an analyst.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DepartureRates {
    pub kind: String,
    /// The engine departs from an analyst in this way.
    pub engine: f64,
    /// One analyst departs from the other in this way.
    pub analysts: f64,
    /// The engine departs from an analyst in this way and matches the other analyst.
    pub engine_shared: f64,
    /// A 95% interval for `engine` divided by `analysts`, from resampling the set's pieces.
    /// A bound is none where it is infinite, as when the analysts never depart in this way.
    /// Older runs lack it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ratio_interval: Option<[Option<f64>; 2]>,
}

impl PeerSummary {
    /// Sets each kind's interval for the ratio of the engine's departures to the analysts',
    /// given in the order of the kinds.
    pub fn set_ratio_intervals(&mut self, intervals: &[Interval]) {
        for (departure, interval) in self.departures.iter_mut().zip(intervals) {
            let bound = |v: f64| v.is_finite().then_some(v);
            departure.ratio_interval = Some([bound(interval.low), bound(interval.high)]);
        }
    }

    /// Returns the rates under full eq.
    pub fn full_eq(&self) -> Option<&PeerRates> {
        self.rates.get(FULL_EQ)
    }

    fn total(&self, value: impl Fn(&DepartureRates) -> f64) -> f64 {
        self.departures.iter().map(value).sum()
    }

    /// Returns how often the engine departs from an analyst under full eq.
    pub fn engine_departures(&self) -> f64 {
        self.total(|d| d.engine)
    }

    /// Returns how often one analyst departs from the other under full eq.
    pub fn analyst_departures(&self) -> f64 {
        self.total(|d| d.analysts)
    }

    /// Returns the share of the engine's departures from one analyst that match the other.
    pub fn shared_share(&self) -> f64 {
        let departures = self.engine_departures();
        if departures <= 0.0 { 0.0 } else { self.total(|d| d.engine_shared) / departures }
    }

    /// Returns the engine's departures beyond the analysts' own rate, kind by kind.
    pub fn excess_departures(&self) -> f64 {
        self.total(|d| (d.engine - d.analysts).max(0.0))
    }
}

#[cfg(test)]
#[path = "peer_agreement_tests.rs"]
mod tests;
