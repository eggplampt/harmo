//! Chooses which candidates go on the sheet, and in what order, from a seed.

use super::candidates::{Candidate, Source};
use std::collections::BTreeSet;

/// How many items of each source the sheet holds by default.
pub const DEFAULT_COUNTS: [(Source, usize); 5] = [
    (Source::Engine, 36),
    (Source::EngineShared, 8),
    (Source::ExpertContested, 24),
    (Source::Expert, 24),
    (Source::Misplaced, 20),
];

/// A candidate with the index of its piece.
pub struct Chosen<'a> {
    pub piece: usize,
    pub candidate: &'a Candidate,
}

/// Chooses up to `count` candidates of each source, at most one from a piece for each source,
/// and returns them in an order that does not depend on their source.
/// The same seed always gives the same sheet.
pub fn choose<'a>(pieces: &'a [Vec<Candidate>], counts: &[(Source, usize)], seed: u64) -> Vec<Chosen<'a>> {
    let all = pieces.iter().enumerate().flat_map(|(piece, found)| found.iter().map(move |c| (piece, c)));
    let mut ranked: Vec<(u64, usize, &Candidate)> =
        all.map(|(piece, c)| (mix(seed, piece as u64, c.start as u64, c.source as u64), piece, c)).collect();
    ranked.sort_by_key(|&(rank, ..)| rank);
    let mut taken: BTreeSet<(Source, usize)> = BTreeSet::new();
    let mut chosen = Vec::new();
    for (_, piece, candidate) in ranked {
        let wanted = counts.iter().find(|(source, _)| *source == candidate.source).map_or(0, |(_, n)| *n);
        let held = taken.iter().filter(|(source, _)| *source == candidate.source).count();
        if held < wanted && taken.insert((candidate.source, piece)) {
            chosen.push(Chosen { piece, candidate });
        }
    }
    chosen
}

/// Mixes the seed with a candidate's piece, place and source into a rank (the SplitMix64 finalizer).
fn mix(seed: u64, piece: u64, start: u64, source: u64) -> u64 {
    let mut value =
        seed ^ piece.wrapping_mul(0x9E3779B97F4A7C15) ^ start.rotate_left(24) ^ source.rotate_left(48);
    for (shift, factor) in [(30, 0xBF58476D1CE4E5B9), (27, 0x94D049BB133111EB)] {
        value = (value ^ (value >> shift)).wrapping_mul(factor);
    }
    value ^ (value >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn candidate(source: Source, start: usize) -> Candidate {
        Candidate { source, start, end: start + 8, shown: vec![] }
    }

    fn pieces() -> Vec<Vec<Candidate>> {
        let piece =
            || (0..4).map(|i| candidate(Source::Engine, 8 * i)).chain([candidate(Source::Misplaced, 0)]);
        vec![piece().collect(), piece().collect(), piece().collect()]
    }

    #[test]
    fn takes_at_most_one_candidate_of_a_source_from_a_piece() {
        assert_eq!(choose(&pieces(), &[(Source::Engine, 10)], 1).len(), 3);
    }

    #[test]
    fn takes_no_more_than_the_count_of_a_source() {
        assert_eq!(choose(&pieces(), &[(Source::Engine, 2), (Source::Misplaced, 1)], 1).len(), 3);
    }

    #[test]
    fn the_same_seed_gives_the_same_choice() {
        let starts = |seed| {
            choose(&pieces(), &DEFAULT_COUNTS, seed).iter().map(|c| c.candidate.start).collect::<Vec<_>>()
        };
        assert_eq!(starts(7), starts(7));
    }
}
