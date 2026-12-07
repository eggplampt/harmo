//! What leaving each hypothesis in the beam scores, and which of them a new segment opens after.

use super::chord_hooks::{ChordCloseContext, ChordHistory, ChordRivalContext, ChordTransitionContext, Rival};
use super::key_contexts::{KeyCloseContext, KeyDepartureContext, KeyHistory, KeyTransitionContext};
use super::model::{ChordHypothesisId, ChordSegment, KeyHypothesisId, KeySegment};
use super::moment::Moment;
use super::proposals::{LayerScores, Opening, ProposedChord};
use super::ruleset::RuleSet;
use std::collections::HashMap;

/// What leaving a chord hypothesis on the moment's slice scores in the chord layer.
pub struct ChordExit {
    /// The chord hypothesis, or `ChordHypothesisId::NONE` at the start of the piece.
    pub chord_hypothesis: ChordHypothesisId,
    /// The chord hypothesis's score before it is left.
    pub score: f32,
    /// The chord close rules' score of the chord hypothesis's last segment.
    pub close: f32,
    /// The chord transition rules' score of opening each proposed chord after the chord hypothesis,
    /// in the order of `Proposals::chords`.
    pub transitions: Vec<f32>,
    /// The chord rival hooks' groups for the last segment, in rule order.
    pub rivals: Vec<Option<Rival>>,
    /// Whether the last segment follows its bass rather than a rival bass.
    pub follows_bass: bool,
}

/// What leaving a hypothesis on the moment's slice scores in the key layer.
/// Its departure scores count only for new readings in another key.
pub struct KeyExit {
    /// The hypothesis, or `KeyHypothesisId::NONE` at the start of the piece.
    pub hypothesis: KeyHypothesisId,
    /// The position in `Exits::chords` of the exit of the chord hypothesis that the hypothesis interprets.
    pub chord_exit: usize,
    /// The hypothesis's own score before it is left, in the key layer alone.
    pub score: f32,
    /// The hypothesis's last segment, or `None` at the start of the piece.
    pub segment: Option<KeySegment>,
    /// The key close rules' score of the last segment.
    pub close: f32,
    pub departures: Vec<f32>,
}

/// The exits of every hypothesis in the beam, and one exit for each chord hypothesis that they interpret.
pub struct Exits {
    pub chords: Vec<ChordExit>,
    pub keys: Vec<KeyExit>,
}

/// A hypothesis that a new reading opens after.
#[derive(Clone, Copy)]
pub struct Predecessor {
    /// The position of the hypothesis's exit in `Exits::keys`.
    pub exit: usize,
    /// The score of the path up to the new segment in each layer, closing and transition scores included.
    pub score: LayerScores,
}

/// The exits of the chord hypotheses that the hypotheses in the beam interpret,
/// before the hypotheses' own exits are scored.
pub struct ChordExits {
    chords: Vec<ChordExit>,
    /// The position in `chords` of the exit of each hypothesis's chord hypothesis, in beam order.
    positions: Vec<usize>,
}

impl ChordExits {
    /// Returns one exit for each chord hypothesis that the hypotheses in the beam interpret,
    /// or the exit from the start of the piece when the beam is empty.
    pub fn of(
        moment: &Moment,
        beam: &[KeyHypothesisId],
        proposed: &[ProposedChord],
        rules: &RuleSet,
    ) -> ChordExits {
        if beam.is_empty() {
            let start = chord_exit_from_start(moment, proposed, rules);
            return ChordExits { chords: vec![start], positions: Vec::new() };
        }
        let mut chords = Vec::new();
        let mut seen: HashMap<ChordHypothesisId, usize> = HashMap::new();
        let mut position = |hypothesis: &KeyHypothesisId| {
            let chord_hypothesis = moment.layers.key.get(*hypothesis).reads;
            *seen.entry(chord_hypothesis).or_insert_with(|| {
                chords.push(chord_exit(moment, chord_hypothesis, proposed, rules));
                chords.len() - 1
            })
        };
        let positions = beam.iter().map(&mut position).collect();
        ChordExits { chords, positions }
    }

    /// Adds the exits of the hypotheses in the beam,
    /// or the exit from the start of the piece when the beam is empty.
    pub fn with_keys(self, moment: &Moment, beam: &[KeyHypothesisId], rules: &RuleSet) -> Exits {
        let exit = |(&hypothesis, &chord_exit): (&KeyHypothesisId, &usize)| {
            key_exit(moment, hypothesis, chord_exit, rules)
        };
        let mut keys: Vec<KeyExit> = beam.iter().zip(&self.positions).map(exit).collect();
        if beam.is_empty() {
            keys.push(key_exit_from_start());
        }
        Exits { chords: self.chords, keys }
    }
}

fn chord_exit_from_start(moment: &Moment, proposed: &[ProposedChord], rules: &RuleSet) -> ChordExit {
    let transitions = chord_transitions(moment, ChordHypothesisId::NONE, proposed, rules);
    let none = ChordHypothesisId::NONE;
    let rivals = Vec::new();
    ChordExit { chord_hypothesis: none, score: 0.0, close: 0.0, transitions, rivals, follows_bass: true }
}

fn key_exit_from_start() -> KeyExit {
    let departures = Vec::new();
    let none = KeyHypothesisId::NONE;
    KeyExit { hypothesis: none, chord_exit: 0, score: 0.0, segment: None, close: 0.0, departures }
}

impl Exits {
    /// Returns the exits of the hypotheses in the beam,
    /// or the exit from the start of the piece when the beam is empty.
    pub fn of(
        moment: &Moment,
        beam: &[KeyHypothesisId],
        proposed: &[ProposedChord],
        rules: &RuleSet,
    ) -> Exits {
        ChordExits::of(moment, beam, proposed, rules).with_keys(moment, beam, rules)
    }

    /// Finds the hypotheses that a new reading opens after: the one that leads into it best;
    /// for each rival hook that puts that hypothesis's last segment in a group,
    /// the best one whose last segment is another member of the group, its lead-in lowered by that member's cost;
    /// and, until `key_parents` keys are represented, the best one whose last segment
    /// is in a key that none of the others found this way is in. Returns them best first.
    pub fn predecessors(
        &self,
        opening: &Opening,
        moment: &Moment,
        rules: &RuleSet,
        key_parents: usize,
    ) -> Vec<Predecessor> {
        let lead_in = |position: usize| self.lead_in(position, opening, moment, rules);
        let scored: Vec<Predecessor> = (0..self.keys.len()).map(lead_in).collect();
        let follows = |p: &Predecessor| self.chords[self.keys[p.exit].chord_exit].follows_bass;
        let best_of = |scored: &[Predecessor], positions: &mut dyn Iterator<Item = usize>| {
            best_of(scored, positions, &follows)
        };
        let Some(best) = best_of(&scored, &mut (0..scored.len())) else {
            return vec![];
        };
        let rival = |i: usize, rule: usize| self.rivals_of(scored[i].exit)[rule];
        let mut found = vec![best];
        let mut costs = Vec::new();
        for (rule, best_rival) in self.rivals_of(scored[best].exit).iter().enumerate() {
            let Some(best_rival) = *best_rival else {
                continue;
            };
            let is_rival = |&i: &usize| rival(i, rule).is_some_and(|r| r.is_rival_of(best_rival));
            if let Some(found_rival) =
                best_of(&scored, &mut (0..scored.len()).filter(is_rival)).filter(|r| !found.contains(r))
            {
                found.push(found_rival);
                costs.push((found_rival, rival(found_rival, rule).map_or(0.0, |r| r.cost)));
            }
        }
        let key_of = |i: usize| self.keys[scored[i].exit].segment.as_ref().map(|s| s.function.key);
        let mut keys = vec![key_of(best)];
        while keys.len() < key_parents {
            let in_new_key = |&i: &usize| !keys.contains(&key_of(i));
            let Some(parent) = best_of(&scored, &mut (0..scored.len()).filter(in_new_key)) else {
                break;
            };
            keys.push(key_of(parent));
            if !found.contains(&parent) {
                found.push(parent);
            }
        }
        let charged = |i: usize| {
            let cost = costs.iter().find(|(at, _)| *at == i).map_or(0.0, |(_, cost)| *cost);
            let score = LayerScores { chord: scored[i].score.chord - cost, ..scored[i].score };
            Predecessor { score, ..scored[i] }
        };
        found.into_iter().map(charged).collect()
    }

    /// Returns the rival groups of the last segment of the chord hypothesis that a hypothesis reads.
    fn rivals_of(&self, position: usize) -> &[Option<Rival>] {
        &self.chords[self.keys[position].chord_exit].rivals
    }

    /// Scores opening a new reading after the hypothesis of one exit.
    fn lead_in(&self, position: usize, opening: &Opening, moment: &Moment, rules: &RuleSet) -> Predecessor {
        let exit = &self.keys[position];
        let chord_exit = &self.chords[exit.chord_exit];
        let chord_transition = chord_exit.transitions[opening.chord_index];
        let (slice, history) = (moment.slice(), moment.history(exit.hypothesis));
        let context =
            KeyTransitionContext { previous: exit.segment.as_ref(), next: &opening.reading, slice, history };
        let chord = chord_exit.score + chord_exit.close + chord_transition;
        let key = exit.score + exit.close + rules.key.score_transition(&context, &exit.departures);
        Predecessor { exit: position, score: LayerScores { chord, key } }
    }
}

/// Returns the best of the predecessors at the given positions, the last of any that tie.
/// Of equally good predecessors, one that follows its segment's bass is kept over one that
/// follows a rival bass, so that a rival leads only where some rule prefers it.
fn best_of(
    scored: &[Predecessor],
    positions: &mut dyn Iterator<Item = usize>,
    follows_bass: &dyn Fn(&Predecessor) -> bool,
) -> Option<usize> {
    let order = |&a: &usize, &b: &usize| {
        let (a, b) = (&scored[a], &scored[b]);
        a.score.total().total_cmp(&b.score.total()).then(follows_bass(a).cmp(&follows_bass(b)))
    };
    positions.max_by(order)
}

fn chord_exit(
    moment: &Moment,
    chord_hypothesis: ChordHypothesisId,
    proposed: &[ProposedChord],
    rules: &RuleSet,
) -> ChordExit {
    let heard = moment.layers.chord.get(chord_hypothesis);
    let close = chord_close(moment.history(chord_hypothesis), &heard.unit, moment.index, rules);
    let transitions = chord_transitions(moment, chord_hypothesis, proposed, rules);
    let start = heard.unit.start as usize;
    let rival = ChordRivalContext {
        segment: &heard.unit,
        slices: &moment.slices[start..moment.index],
        previous_slice: start.checked_sub(1).map(|i| &moment.slices[i]),
    };
    let rivals = rules.chord.rival_groups(&rival);
    let follows_bass = heard.unit.bass.follows == 0;
    ChordExit { chord_hypothesis, score: heard.score, close, transitions, rivals, follows_bass }
}

/// Scores, in the chord layer, opening each proposed chord after a chord hypothesis,
/// or after nothing at the start of the piece.
fn chord_transitions(
    moment: &Moment,
    chord_hypothesis: ChordHypothesisId,
    proposed: &[ProposedChord],
    rules: &RuleSet,
) -> Vec<f32> {
    let previous = (chord_hypothesis != ChordHypothesisId::NONE)
        .then(|| &moment.layers.chord.get(chord_hypothesis).unit);
    let (slice, history) = (moment.slice(), moment.history(chord_hypothesis));
    let score = |next: &ProposedChord| {
        let context = ChordTransitionContext { previous, next: next.chord, slice, history };
        rules.chord.score_transition(&context)
    };
    proposed.iter().map(score).collect()
}

fn key_exit(moment: &Moment, hypothesis: KeyHypothesisId, chord_exit: usize, rules: &RuleSet) -> KeyExit {
    let segment = moment.layers.segment(hypothesis);
    let departure = KeyDepartureContext {
        previous: &segment,
        slice: moment.slice(),
        history: moment.history(hypothesis),
    };
    KeyExit {
        hypothesis,
        chord_exit,
        score: moment.layers.key.get(hypothesis).score,
        segment: Some(segment),
        close: key_close(moment.history(hypothesis), &segment, moment.index, rules),
        departures: rules.key.score_departures(&departure),
    }
}

/// Returns the chord close rules' score of a segment whose last slice is the one before `end`,
/// given the history that the segment ends.
pub fn chord_close(history: ChordHistory, segment: &ChordSegment, end: usize, rules: &RuleSet) -> f32 {
    let slices = history.slices;
    let (span, next_slice) = (&slices[segment.start as usize..end], slices.get(end));
    rules.chord.score_close(&ChordCloseContext { segment, slices: span, next_slice, history })
}

/// Returns the key close rules' score of a segment whose last slice is the one before `end`,
/// given the history that the segment ends.
pub fn key_close(history: KeyHistory, segment: &KeySegment, end: usize, rules: &RuleSet) -> f32 {
    let slices = history.slices;
    let (span, next_slice) = (&slices[segment.heard.start as usize..end], slices.get(end));
    rules.key.score_close(&KeyCloseContext { segment, slices: span, next_slice, history })
}

#[cfg(test)]
#[path = "exits_tests.rs"]
mod tests;
