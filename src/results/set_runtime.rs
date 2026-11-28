//! The search time of each evaluated set, divided by layer.

use crate::bench::runner::PieceResult;
use crate::engine::search_timing::SearchTiming;

/// The search time of a set's pieces, summed over them.
#[derive(Clone, Debug, PartialEq)]
pub struct SetRuntime {
    pub name: String,
    pub pieces: usize,
    pub search: SearchTiming,
}

/// Sums the search time of the pieces of each named set, and of every piece under "all".
pub fn set_runtimes(results: &[PieceResult], names: &[&str]) -> Vec<SetRuntime> {
    names.iter().chain(&["all"]).map(|name| set_runtime(results, name)).collect()
}

fn set_runtime(results: &[PieceResult], name: &str) -> SetRuntime {
    let is_member = |r: &&PieceResult| name == "all" || r.sets.iter().any(|s| s == name);
    let members: Vec<&PieceResult> = results.iter().filter(is_member).collect();
    let search = members.iter().map(|r| &r.timing.search_parts).sum();
    SetRuntime { name: name.to_string(), pieces: members.len(), search }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bench::runner::Timing;

    fn piece(set: &str, chord: f64) -> PieceResult {
        let search_parts = SearchTiming { chord, key: 1.0, shared: 0.5 };
        PieceResult {
            id: format!("{set} piece"),
            sets: vec![set.to_string()],
            slices: 1,
            seconds: 0.0,
            accuracy: Default::default(),
            agreement: None,
            offer_delays: None,
            timing: Timing { search_parts, ..Timing::default() },
        }
    }

    #[test]
    fn sums_the_search_time_of_a_sets_pieces() {
        let runtimes = set_runtimes(&[piece("tune", 1.0), piece("tune", 2.0), piece("test", 4.0)], &["tune"]);
        assert_eq!(runtimes[0].search, SearchTiming { chord: 3.0, key: 2.0, shared: 1.0 });
    }

    #[test]
    fn counts_every_piece_under_all() {
        let runtimes = set_runtimes(&[piece("tune", 1.0), piece("test", 4.0)], &["tune"]);
        assert_eq!((runtimes[1].name.as_str(), runtimes[1].pieces), ("all", 2));
    }
}
