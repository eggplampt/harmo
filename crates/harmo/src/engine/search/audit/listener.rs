//! What the search that holds a listener state (`Config::listener_state`) did after a slice with the hypotheses
//! that came through the tests of evidence: which the opening key ruled out, which state each left, which were
//! held and which were merged into one held for the same state. Tests read it with the stored layers to check
//! the design's properties (see `properties`).

use crate::engine::merged::Merged;
use crate::engine::model::KeyHypothesisId;
use crate::engine::search::listener::merge::{identity, opening_merged};
use crate::engine::search::listener::opening::{RuledOut, Stated};
use crate::engine::search::listener::state::ListenerState;
use crate::engine::search::pending::Pending;
use crate::memory::key::play::KeyPlay;

/// A hypothesis that came through the opening key's tests, with the state it leaves.
#[derive(Clone, Debug)]
pub struct StatedRecord {
    pub state: ListenerState,
    /// The keys in play at the slice before.
    pub play_before: KeyPlay,
    pub score: f32,
    /// The hypothesis it grew from at the slice before.
    pub parent: KeyHypothesisId,
    /// Whether it opens a segment at the slice.
    pub opens: bool,
    /// The histories merged into it where its segment opens, before it met the others of its state.
    pub opening_merged: Vec<Merged>,
}

/// What the listener-state search did after one slice.
#[derive(Clone, Debug, Default)]
pub struct ListenerRecord {
    /// How many hypotheses came to it from the tests of evidence.
    pub proposed: usize,
    pub ruled: RuledOut,
    /// Those not ruled out, each with its state.
    pub stated: Vec<StatedRecord>,
    /// For each hypothesis held, best first, its index in `stated`.
    pub held: Vec<usize>,
    /// For each answer carried beside a hypothesis held (`search::listener::answers`), best first, its index in
    /// `stated` and the position in `held` of the hypothesis held for its state.
    pub answers: Vec<(usize, usize)>,
    /// The hypotheses stored for those held, in the same order, then for the answers carried, once the slice is
    /// committed; shorter where the safety stop cut what was held.
    pub stored: Vec<KeyHypothesisId>,
}

impl ListenerRecord {
    /// Records the hypotheses not ruled out, given how many came from the tests of evidence.
    pub fn record_stated(
        &mut self,
        pending: &Pending,
        stated: &[Stated],
        (proposed, ruled): (usize, RuledOut),
    ) {
        self.proposed = proposed;
        self.ruled = ruled;
        self.stated = stated.iter().map(|(h, states)| stated_record(pending, h, *states)).collect();
    }

    /// Records which of the stated hypotheses are held, best first, from their parents, states and scores. A state
    /// held may hold more local tonics than the hypothesis stated, where the key set merged others into it.
    pub fn record_held(&mut self, held: &[(KeyHypothesisId, ListenerState, f32)]) {
        let position = |(parent, state, score): &(KeyHypothesisId, ListenerState, f32)| {
            let same = |s: &&StatedRecord| {
                s.parent == *parent && identity(&s.state) == identity(state) && s.score == *score
            };
            self.stated.iter().position(|s| same(&s)).expect("a held hypothesis was stated")
        };
        self.held = held.iter().map(position).collect();
    }

    /// Records which of the stated hypotheses are carried as answers beside one held, best first, from their
    /// parents, states and scores, each with the position in `held` of the one held for its state.
    pub fn record_answers(&mut self, answers: &[((KeyHypothesisId, ListenerState, f32), usize)]) {
        let position = |&((parent, state, score), _): &((KeyHypothesisId, ListenerState, f32), usize)| {
            let same = |s: &&StatedRecord| {
                s.parent == parent && identity(&s.state) == identity(&state) && s.score == score
            };
            self.stated.iter().position(|s| same(&s)).expect("an answer carried was stated")
        };
        self.answers = answers.iter().map(|answer| (position(answer), answer.1)).collect();
    }

    /// Returns how many stated hypotheses were merged into one held for the same state, not carried as answers.
    pub fn merged(&self) -> usize {
        self.stated.len() - self.held.len() - self.answers.len()
    }
}

fn stated_record(
    pending: &Pending,
    hypothesis: &crate::engine::search::pending::PendingKeyHypothesis,
    (state, play_before): (ListenerState, KeyPlay),
) -> StatedRecord {
    let opens = hypothesis.parent == hypothesis.previous;
    let opening_merged = opening_merged(pending, hypothesis).to_vec();
    let (score, parent) = (pending.score(hypothesis), hypothesis.parent);
    StatedRecord { state, play_before, score, parent, opens, opening_merged }
}
