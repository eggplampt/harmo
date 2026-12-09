//! The key reserve: beside the beam, the best hypothesis so far whose current segment is in each key,
//! so that no key's best lineage is pruned.
//!
//! This is the state that Temperley's key model keeps for every key (2001, pp. 15–19, 189):
//! the best interpretation so far that ends in it, scored by the music heard up to the present.
//! A hypothesis in the reserve is held beside the beam, at another level of detail, so it extends
//! and opens new segments as the hypotheses held there do, but never enters the beam or leads into it.

use super::parents::Level;
use super::pending::{Pending, PendingKeyHypothesis};
use crate::theory::key::Key;
use std::collections::HashMap;

/// Whether the search keeps a key reserve, and what it may change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ReserveMode {
    Off,
    /// The reserve only adds to the readings offered.
    Beside,
    /// The reserve also competes in the ranking at the end, so the retrospective reading may come from it.
    Final,
}

#[derive(Clone, Copy, Debug)]
pub struct KeyReserve {
    pub mode: ReserveMode,
    /// How far below the beam's best hypothesis a key's best hypothesis may fall and still be kept.
    pub margin: f32,
}

impl KeyReserve {
    pub const OFF: KeyReserve = KeyReserve { mode: ReserveMode::Off, margin: f32::INFINITY };
}

/// A pending hypothesis by the level it was proposed at and its index there.
pub type PendingPosition = (Level, usize);

/// Returns, for each key whose best pending hypothesis the beam did not keep,
/// that hypothesis, if it lies within the reserve's margin of the beam's best.
/// `beam` is the beam that pruning kept, best first.
pub fn select_reserve(
    pending: &Pending,
    beam: &[PendingKeyHypothesis],
    reserve: KeyReserve,
) -> Vec<PendingPosition> {
    if reserve.mode == ReserveMode::Off {
        return Vec::new();
    }
    let floor = beam.first().map_or(f32::NEG_INFINITY, |best| pending.score(best) - reserve.margin);
    let mut kept: HashMap<Key, f32> = HashMap::new();
    for hypothesis in beam {
        let best = kept.entry(hypothesis.unit.key).or_insert(f32::NEG_INFINITY);
        *best = best.max(pending.score(hypothesis));
    }
    let mut best: HashMap<Key, (f32, PendingPosition)> = HashMap::new();
    let levels = [(Level::Beam, &pending.key), (Level::Detail, &pending.detail)];
    for (level, proposed) in levels {
        for (index, hypothesis) in proposed.hypotheses.iter().enumerate() {
            let score = pending.score(hypothesis);
            let entry = best.entry(hypothesis.unit.key).or_insert((f32::NEG_INFINITY, (level, index)));
            if score > entry.0 {
                *entry = (score, (level, index));
            }
        }
    }
    let is_new = |key: &Key, score: f32| score >= floor && kept.get(key).is_none_or(|&k| k < score);
    let mut chosen: Vec<(f32, PendingPosition)> =
        best.into_iter().filter(|(key, (score, _))| is_new(key, *score)).map(|(_, best)| best).collect();
    chosen.sort_by(|a, b| b.0.total_cmp(&a.0).then(position_order(a.1).cmp(&position_order(b.1))));
    chosen.into_iter().map(|(_, position)| position).collect()
}

/// Orders positions with equal scores, so the reserve does not depend on the order of a hash map.
fn position_order((level, index): PendingPosition) -> (bool, usize) {
    (level == Level::Detail, index)
}

/// Returns the pending hypotheses at the positions given.
pub fn hypotheses_at(pending: &Pending, positions: &[PendingPosition]) -> Vec<PendingKeyHypothesis> {
    let at = |&(level, index): &PendingPosition| match level {
        Level::Beam => pending.key.hypotheses[index],
        Level::Detail => pending.detail.hypotheses[index],
    };
    positions.iter().map(at).collect()
}

#[cfg(test)]
#[path = "key_reserve_tests.rs"]
mod tests;
