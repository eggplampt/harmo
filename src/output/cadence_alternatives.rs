//! Ranks the cadence readings that the hypotheses of a beam imply for one arrival.

use crate::cadence::Cadence;
use serde::Serialize;

/// A cadence's type and key, without its place.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct CadenceReading {
    /// PAC, IAC, HC or DC.
    pub kind: &'static str,
    pub key: String,
}

impl CadenceReading {
    pub fn of(cadence: &Cadence) -> CadenceReading {
        CadenceReading { kind: cadence.kind.abbreviation(), key: cadence.key.name() }
    }
}

/// A cadence reading of an arrival, or no cadence, with the score gap of the best hypothesis implying it.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct Ranked {
    pub cadence: Option<CadenceReading>,
    pub score_gap: f32,
}

/// The ranking of one arrival's cadence readings against the reading the top reading holds.
#[derive(PartialEq, Debug)]
pub struct Ranking {
    /// The score gap of the held reading, when some hypothesis implies it.
    pub own_gap: Option<f32>,
    /// The other readings, smallest gap first.
    pub alternatives: Vec<Ranked>,
}

/// Ranks the readings that hypotheses imply, each given with its hypothesis's score gap, as offered
/// readings are ranked: each reading once, at its smallest gap, smallest first, and at most `count`
/// readings counting the held one.
pub fn rank_alternatives(
    implied: &[(Option<CadenceReading>, f32)],
    held: Option<CadenceReading>,
    count: usize,
) -> Ranking {
    let mut ranked: Vec<Ranked> = Vec::new();
    let mut by_gap = implied.to_vec();
    by_gap.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (cadence, score_gap) in by_gap {
        if !ranked.iter().any(|r| r.cadence == cadence) {
            ranked.push(Ranked { cadence, score_gap });
        }
    }
    let own_gap = ranked.iter().find(|r| r.cadence == held).map(|r| r.score_gap);
    let others = ranked.into_iter().filter(|r| r.cadence != held);
    Ranking { own_gap, alternatives: others.take(count.saturating_sub(1)).collect() }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reading(kind: &'static str, key: &str) -> Option<CadenceReading> {
        Some(CadenceReading { kind, key: key.into() })
    }

    fn implied() -> Vec<(Option<CadenceReading>, f32)> {
        vec![
            (reading("PAC", "C"), 0.0),
            (reading("HC", "G"), 0.6),
            (None, 0.9),
            (reading("HC", "G"), 1.2),
            (reading("PAC", "C"), 1.5),
            (reading("IAC", "C"), 2.0),
        ]
    }

    #[test]
    fn the_held_reading_takes_the_gap_of_its_best_hypothesis() {
        assert_eq!(rank_alternatives(&implied(), reading("PAC", "C"), 4).own_gap, Some(0.0));
    }

    #[test]
    fn alternatives_are_listed_once_at_their_smallest_gap_smallest_first() {
        let gaps: Vec<f32> = rank_alternatives(&implied(), reading("PAC", "C"), 4)
            .alternatives
            .iter()
            .map(|r| r.score_gap)
            .collect();
        assert_eq!(gaps, vec![0.6, 0.9, 2.0]);
    }

    #[test]
    fn no_cadence_is_an_alternative_like_any_other() {
        let ranking = rank_alternatives(&implied(), reading("PAC", "C"), 4);
        assert_eq!(ranking.alternatives[1].cadence, None);
    }

    #[test]
    fn the_count_includes_the_held_reading() {
        assert_eq!(rank_alternatives(&implied(), reading("PAC", "C"), 2).alternatives.len(), 1);
    }

    #[test]
    fn a_held_reading_that_no_hypothesis_implies_has_no_gap() {
        assert_eq!(rank_alternatives(&implied(), reading("DC", "C"), 4).own_gap, None);
    }

    #[test]
    fn gaps_given_out_of_order_are_ranked_smallest_first() {
        let implied = vec![(None, 0.8), (reading("HC", "G"), 0.3)];
        assert_eq!(
            rank_alternatives(&implied, reading("PAC", "C"), 4).alternatives[0].cadence,
            reading("HC", "G")
        );
    }
}
