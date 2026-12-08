//! The committed key at the time: the key a listener holds at each moment,
//! changed only when another key leads it clearly.
//!
//! At each slice, the beam a short time later (see `EvalConfig::offer_lag`) holds hypotheses that read the
//! slice in several keys. Each key gets a **belief**: the score of its best hypothesis, or the log-sum-exp
//! of the scores of all its hypotheses, which treats the beam as a sum over the ways the key could be right
//! (Temperley 2007, pp. 116–118, reads a key's probability as such a sum).
//! The committed key starts as the leading key at the first slice whose beam holds a key, and changes
//! to the leading key only when that key's belief exceeds the committed key's by more than a margin,
//! or when no hypothesis of the beam holds the committed key any longer.
//! A listener holds a key once heard for many seconds (Farbood 2016), so this is the key a listener would
//! name, beside the key of the single best hypothesis.

use super::runner::lagged_beam;
use crate::engine::history::segment_at;
use crate::engine::model::KeyHypothesisId;
use crate::engine::search::Analysis;
use crate::score::slicing::Slice;
use crate::theory::key::Key;

/// How the hypotheses of a beam that hold one key make up the belief in that key.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum KeyBelief {
    /// The score of the key's best hypothesis.
    Best,
    /// `temperature` times the log of the sum of `exp(score / temperature)` over the key's hypotheses.
    Sum { temperature: f32 },
}

impl KeyBelief {
    pub fn name(self) -> String {
        match self {
            KeyBelief::Best => "best".to_string(),
            KeyBelief::Sum { temperature } => format!("sum at {temperature}"),
        }
    }
}

/// The beliefs that the bench reports: the best hypothesis, and sums at two temperatures.
pub const KEY_BELIEFS: [KeyBelief; 3] =
    [KeyBelief::Best, KeyBelief::Sum { temperature: 1.0 }, KeyBelief::Sum { temperature: 2.0 }];

/// A key held by some hypotheses of a beam for one slice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HeldKey {
    pub key: Key,
    /// The best hypothesis holding the key.
    pub holder: KeyHypothesisId,
    pub belief: f32,
}

/// Returns, for each slice, the committed key at the time with its best holder,
/// or `None` where the beam holds no key.
pub fn committed_keys(
    analysis: &Analysis,
    slices: &[Slice],
    (lag, margin): (f64, f32),
    belief: KeyBelief,
) -> Vec<Option<HeldKey>> {
    let held: Vec<Vec<HeldKey>> =
        (0..slices.len()).map(|at| held_keys(analysis, slices, (at, lag), belief)).collect();
    commit(&held, margin)
}

/// Walks the slices in order, keeping the committed key until another leads it by more than `margin`.
/// Each slice's keys must be given best first.
pub fn commit(held: &[Vec<HeldKey>], margin: f32) -> Vec<Option<HeldKey>> {
    let mut committed: Option<Key> = None;
    let mut keys = Vec::with_capacity(held.len());
    for slice in held {
        let Some(leader) = slice.first() else {
            keys.push(None);
            continue;
        };
        let kept = committed.and_then(|key| slice.iter().find(|held| held.key == key));
        let next = match kept {
            Some(kept) if leader.belief - kept.belief <= margin => *kept,
            _ => *leader,
        };
        committed = Some(next.key);
        keys.push(Some(next));
    }
    keys
}

/// Returns the keys in which the hypotheses of the beam a short time after slice `at` read it,
/// with their beliefs, best first.
pub fn held_keys(
    analysis: &Analysis,
    slices: &[Slice],
    (at, lag): (usize, f64),
    belief: KeyBelief,
) -> Vec<HeldKey> {
    let Some(beam) = lagged_beam(analysis, slices, at, lag) else {
        return vec![];
    };
    let scored = beam.iter().filter_map(|hypothesis| {
        let key = segment_at(analysis, hypothesis, at)?.function.key;
        Some((key, hypothesis, analysis.layers.score(hypothesis)))
    });
    beliefs(scored, belief)
}

/// Groups scored hypotheses, given best first, by key and returns each key's belief, best first.
pub fn beliefs(scored: impl Iterator<Item = (Key, KeyHypothesisId, f32)>, belief: KeyBelief) -> Vec<HeldKey> {
    let mut groups: Vec<(HeldKey, Vec<f32>)> = Vec::new();
    for (key, hypothesis, score) in scored {
        match groups.iter_mut().find(|(held, _)| held.key == key) {
            Some((_, scores)) => scores.push(score),
            None => groups.push((HeldKey { key, holder: hypothesis, belief: score }, vec![score])),
        }
    }
    let mut held: Vec<HeldKey> = groups
        .into_iter()
        .map(|(held, scores)| HeldKey { belief: combine(&scores, belief), ..held })
        .collect();
    held.sort_by(|a, b| b.belief.total_cmp(&a.belief));
    held
}

/// Combines the scores of one key's hypotheses, best first, into the key's belief.
fn combine(scores: &[f32], belief: KeyBelief) -> f32 {
    match belief {
        KeyBelief::Best => scores[0],
        KeyBelief::Sum { temperature } => {
            let best = scores[0];
            let sum: f32 = scores.iter().map(|s| ((s - best) / temperature).exp()).sum();
            best + temperature * sum.ln()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(name: &str) -> Key {
        Key::parse(name, "major").unwrap()
    }

    fn held(name: &str, belief: f32) -> HeldKey {
        HeldKey { key: key(name), holder: KeyHypothesisId::new(0), belief }
    }

    fn committed(slices: &[Vec<HeldKey>]) -> Vec<Option<Key>> {
        commit(slices, 1.0).into_iter().map(|h| h.map(|h| h.key)).collect()
    }

    #[test]
    fn the_opening_commits_to_the_leading_key() {
        assert_eq!(committed(&[vec![held("G", 0.0), held("C", -0.5)]]), vec![Some(key("G"))]);
    }

    #[test]
    fn a_lead_within_the_margin_keeps_the_committed_key() {
        let slices = [vec![held("C", 0.0)], vec![held("G", 0.0), held("C", -1.0)]];
        assert_eq!(committed(&slices)[1], Some(key("C")));
    }

    #[test]
    fn a_lead_beyond_the_margin_changes_the_committed_key() {
        let slices = [vec![held("C", 0.0)], vec![held("G", 0.0), held("C", -1.5)]];
        assert_eq!(committed(&slices)[1], Some(key("G")));
    }

    #[test]
    fn a_committed_key_that_no_hypothesis_holds_gives_way_to_the_leader() {
        let slices = [vec![held("C", 0.0)], vec![held("G", 0.0), held("D", -0.1)]];
        assert_eq!(committed(&slices)[1], Some(key("G")));
    }

    #[test]
    fn a_slice_without_keys_has_none_and_keeps_the_commitment() {
        let slices = [vec![held("C", 0.0)], vec![], vec![held("G", 0.0), held("C", -0.5)]];
        assert_eq!(committed(&slices), vec![Some(key("C")), None, Some(key("C"))]);
    }

    fn scored(entries: &[(&str, f32)]) -> Vec<(Key, KeyHypothesisId, f32)> {
        entries.iter().enumerate().map(|(i, (k, s))| (key(k), KeyHypothesisId::new(i as u32), *s)).collect()
    }

    #[test]
    fn the_best_belief_is_the_best_hypothesis_score() {
        let held = beliefs(scored(&[("C", 0.0), ("G", -0.5), ("G", -0.6)]).into_iter(), KeyBelief::Best);
        assert_eq!(held.iter().map(|h| h.key).collect::<Vec<_>>(), vec![key("C"), key("G")]);
    }

    #[test]
    fn a_sum_can_put_a_key_with_many_hypotheses_ahead() {
        let entries = scored(&[("C", 0.0), ("G", -0.5), ("G", -0.6)]);
        let held = beliefs(entries.into_iter(), KeyBelief::Sum { temperature: 1.0 });
        assert_eq!(held[0].key, key("G"));
    }

    #[test]
    fn a_sum_keeps_the_best_hypothesis_as_holder() {
        let entries = scored(&[("C", 0.0), ("G", -0.5), ("G", -0.6)]);
        let held = beliefs(entries.into_iter(), KeyBelief::Sum { temperature: 1.0 });
        assert_eq!(held[0].holder, KeyHypothesisId::new(1));
    }

    #[test]
    fn a_sum_of_one_hypothesis_is_its_score() {
        assert!((combine(&[-2.0], KeyBelief::Sum { temperature: 2.0 }) + 2.0).abs() < 1e-6);
    }
}
