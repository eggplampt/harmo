//! The search time of each evaluated set, divided by layer, and the size of its search.

use crate::bench::runner::PieceResult;
use crate::engine::search_timing::SearchTiming;

/// The search time of a set's pieces, summed over them, and the size of their search.
#[derive(Clone, Debug, PartialEq)]
pub struct SetRuntime {
    pub name: String,
    pub pieces: usize,
    pub search: SearchTiming,
    pub slices: usize,
    /// The number of chord hypotheses that the search kept, over all slices.
    pub chord_hypotheses: usize,
}

impl SetRuntime {
    /// Returns the mean number of chord hypotheses that the search kept after each slice.
    pub fn chord_hypotheses_per_slice(&self) -> f64 {
        self.chord_hypotheses as f64 / self.slices.max(1) as f64
    }
}

/// Sums the search time of the pieces of each named set, and of every piece under "all".
pub fn set_runtimes(results: &[PieceResult], names: &[&str]) -> Vec<SetRuntime> {
    names.iter().chain(&["all"]).map(|name| set_runtime(results, name)).collect()
}

fn set_runtime(results: &[PieceResult], name: &str) -> SetRuntime {
    let is_member = |r: &&PieceResult| name == "all" || r.sets.iter().any(|s| s == name);
    let members: Vec<&PieceResult> = results.iter().filter(is_member).collect();
    let search = members.iter().map(|r| &r.timing.search_parts).sum();
    let slices = members.iter().map(|r| r.slices).sum();
    let chord_hypotheses = members.iter().map(|r| r.timing.chord_hypotheses).sum();
    SetRuntime { name: name.to_string(), pieces: members.len(), search, slices, chord_hypotheses }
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
            slices: 2,
            seconds: 0.0,
            accuracy: Default::default(),
            agreement: None,
            offer_delays: None,
            revision_window: None,
            stability: Default::default(),
            key_status: Default::default(),
            committed_key: Default::default(),
            calibration: None,
            interpretive_spans: None,
            cadences: None,
            phrases: None,
            closure: None,
            surface: Default::default(),
            practical: Default::default(),
            timing: Timing { search_parts, chord_hypotheses: 6, ..Timing::default() },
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

    #[test]
    fn gives_the_chord_hypotheses_kept_per_slice() {
        let runtimes = set_runtimes(&[piece("tune", 1.0), piece("test", 4.0)], &["tune"]);
        assert_eq!(runtimes[1].chord_hypotheses_per_slice(), 3.0);
    }
}
