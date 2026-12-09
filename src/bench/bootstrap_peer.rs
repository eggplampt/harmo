//! Bootstrap intervals for the engine as a third analyst: the ratio of each kind of departure
//! to the analysts' own rate, and the change in agreement with each analyst from a previous run.

use super::bootstrap::{Interval, PairedPiece, RESAMPLES, bootstrap, bootstrap_statistic};
use super::peer_agreement::{PEER_MEASURES, PeerCounts, PeerMatches};
use super::report::{RunRecord, SetRecord};
use super::runner::PieceResult;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

const RATIO_SEED: u64 = 4;
const CHANGE_SEED: u64 = 5;

/// The counts of one piece behind its agreement with each analyst, under each of `PEER_MEASURES`.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct PiecePeer {
    pub frames: u64,
    pub matches: Vec<PeerMatches>,
}

impl PiecePeer {
    /// Returns the piece's counts, or none if it has no frames that two analysts label.
    pub fn of(counts: &PeerCounts) -> Option<PiecePeer> {
        (counts.frames > 0).then(|| PiecePeer { frames: counts.frames, matches: counts.matches.to_vec() })
    }
}

/// Returns, for each of `KINDS`, a 95% interval for the engine's rate of departing in that way
/// divided by the analysts', from resampling the pieces with replacement.
/// A resample in which the analysts never depart in that way gives an infinite ratio.
pub fn ratio_intervals(pieces: &[&PeerCounts]) -> Vec<Interval> {
    let counts: Vec<Vec<f64>> = pieces
        .iter()
        .filter(|p| p.frames > 0)
        .map(|p| p.departures.iter().flat_map(|d| [d.engine as f64, d.analysts as f64]).collect())
        .collect();
    if counts.is_empty() {
        return Vec::new();
    }
    let ratios = |sums: &[f64]| sums.chunks(2).map(|pair| divide(pair[0], pair[1])).collect();
    bootstrap_statistic(&counts, (RESAMPLES, RATIO_SEED), ratios)
}

fn divide(engine: f64, analysts: f64) -> f64 {
    if analysts > 0.0 { engine / analysts } else { f64::INFINITY }
}

/// Prints, for each set with two analyses, the change in the first-ranked reading's agreement with the main
/// analyst and with the second under full and full eq, and the first change less the second,
/// with 95% intervals from resampling the set's pieces, paired by id.
/// Pieces missing from either run, or without these counts in the previous run, are left out.
pub fn print_peer_intervals(sets: &[SetRecord], results: &[PieceResult], previous: &RunRecord) {
    let old: HashMap<&str, &PiecePeer> =
        previous.pieces.iter().filter_map(|p| Some((p.id.as_str(), p.peer.as_ref()?))).collect();
    if old.is_empty() {
        println!("third analyst, 95% vs previous: the previous run lacks the counts per piece");
        return;
    }
    for set in sets.iter().filter(|s| s.agreement.is_some()) {
        let members = results.iter().filter(|r| set.name == "all" || r.sets.contains(&set.name));
        let cells: Vec<String> = PEER_MEASURES
            .iter()
            .enumerate()
            .filter_map(|(measure, name)| {
                let pieces: Vec<PairedPiece> =
                    members.clone().filter_map(|r| paired_piece(r, &old, measure)).collect();
                if pieces.is_empty() {
                    return None;
                }
                let [main, second, difference] = bootstrap(&pieces, RESAMPLES, CHANGE_SEED)[..] else {
                    return None;
                };
                let shown = [("main", main), ("second", second), ("main less second", difference)];
                let parts: Vec<String> = shown.iter().map(|(n, i)| format!("{n} {}", format(i))).collect();
                Some(format!("{name}: {}", parts.join("  ")))
            })
            .collect();
        if !cells.is_empty() {
            println!("third analyst, 95% vs previous: {:<22} {}", set.name, cells.join("   "));
        }
    }
}

/// Pairs a piece's frames matching the main analyst and the second under one measure with the
/// previous run's, as changes in matching frames, with the first change less the second.
pub fn paired_piece(
    result: &PieceResult,
    old: &HashMap<&str, &PiecePeer>,
    measure: usize,
) -> Option<PairedPiece> {
    let now = PiecePeer::of(&result.agreement.as_ref()?.peer)?;
    let before = old.get(result.id.as_str())?;
    let (new, previous) = (now.matches.get(measure)?, before.matches.get(measure)?);
    let main = new.engine_first as f64 - previous.engine_first as f64;
    let second = new.engine_second as f64 - previous.engine_second as f64;
    Some(PairedPiece { frames: now.frames as f64, weighted_changes: vec![main, second, main - second] })
}

fn format(interval: &Interval) -> String {
    format!("{:+.3} [{:+.3},{:+.3}]", interval.change, interval.low, interval.high)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bench::peer_departures::KINDS;

    fn counts(engine: u64, analysts: u64) -> PeerCounts {
        let mut counts = PeerCounts { frames: 10, ..PeerCounts::default() };
        counts.departures[0].engine = engine;
        counts.departures[0].analysts = analysts;
        counts
    }

    #[test]
    fn the_ratio_is_the_engines_departures_over_the_analysts() {
        let pieces = [counts(4, 2), counts(2, 1)];
        assert_eq!(ratio_intervals(&pieces.iter().collect::<Vec<_>>())[0].change, 2.0);
    }

    #[test]
    fn a_kind_the_analysts_never_show_has_an_infinite_ratio() {
        let pieces = [counts(4, 0)];
        assert!(ratio_intervals(&pieces.iter().collect::<Vec<_>>())[0].change.is_infinite());
    }

    #[test]
    fn every_kind_gets_an_interval() {
        let pieces = [counts(1, 1)];
        assert_eq!(ratio_intervals(&pieces.iter().collect::<Vec<_>>()).len(), KINDS.len());
    }

    #[test]
    fn a_piece_pairs_its_changes_with_each_analyst_and_their_difference() {
        let mut result = crate::bench::bootstrap_coverage::tests::result("a", 10, 0);
        let peer = &mut result.agreement.as_mut().unwrap().peer;
        peer.frames = 10;
        peer.matches[1] = PeerMatches { engine_first: 8, engine_second: 6, ..PeerMatches::default() };
        let before = PiecePeer {
            frames: 10,
            matches: vec![
                PeerMatches::default(),
                PeerMatches { engine_first: 5, engine_second: 5, ..PeerMatches::default() },
            ],
        };
        let old = HashMap::from([("a", &before)]);
        let piece = paired_piece(&result, &old, 1);
        assert_eq!(piece, Some(PairedPiece { frames: 10.0, weighted_changes: vec![3.0, 1.0, 2.0] }));
    }
}
