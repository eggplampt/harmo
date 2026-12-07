//! Scores of the moves from chord to chord in one reading, for the round 14 succession probe.
//!
//! Each move scores +1 if it follows the norm, −1 if it goes against it, and 0 if the norm says nothing.
//! The chart scoring reads both chords as roles in the reading's own key, on Kostka, Payne and Almén's
//! chart of normal progressions (2023, p. 105), where any chord may follow I, the deceptive V–vi
//! and iii–IV are normal, and an applied chord moves to its target (see `probe_syntax_roles`).
//! A move between keys is off the chart and scores 0.
//! Since nearly every move follows the chart, its +1 rewards a reading for each chord it has;
//! the retrogression scoring keeps only the chart's −1, which rewards no reading for more chords.
//! The root-motion scoring needs no key: a root a fifth down, a step up or a third down scores +1,
//! the reverse motions −1, and a tritone 0. These are the root motions of the chart's normal moves
//! between chords other than I, built on the circle of fifths (Kostka, Payne and Almén 2023, pp. 98, 106).

use super::probe_syntax_roles::{is_syntactic, role_of};
use crate::pitch::pitch_class;
use crate::theory::label::Label;

/// How far ahead of a chord's onset its score may look, in frames: two quarter notes.
pub const LOOKAHEAD: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scoring {
    Chart,
    /// The chart's retrogressions alone, which score −1; every other move scores 0.
    Retrogression,
    RootMotion,
}

/// A chord of a reading: where it begins and its label there.
#[derive(Clone, Copy, Debug)]
pub struct ChordEvent {
    pub onset: usize,
    pub label: Label,
}

/// Splits a reading into chords, starting a new one wherever the root or the key changes.
/// Unlabeled frames continue the chord before them.
pub fn chord_events(labels: &[Option<Label>]) -> Vec<ChordEvent> {
    let mut events: Vec<ChordEvent> = Vec::new();
    for (onset, label) in labels.iter().enumerate() {
        let Some(label) = *label else { continue };
        if events.last().is_none_or(|e| !is_same_chord(&e.label, &label)) {
            events.push(ChordEvent { onset, label });
        }
    }
    events
}

/// The score of the move into each chord; the first chord scores 0.
pub fn move_scores(events: &[ChordEvent], scoring: Scoring) -> Vec<i32> {
    let score = |i: usize| match scoring {
        Scoring::Chart => chart_score(events, i),
        Scoring::Retrogression => chart_score(events, i).min(0),
        Scoring::RootMotion => root_motion_score(&events[i - 1].label, &events[i].label),
    };
    std::iter::once(0).chain((1..events.len()).map(score)).collect()
}

pub fn has_same_root(a: &Label, b: &Label) -> bool {
    pitch_class(a.root) == pitch_class(b.root)
}

fn is_same_chord(a: &Label, b: &Label) -> bool {
    a.key == b.key && has_same_root(a, b)
}

/// Scores the move into chord `i` on the chart. A chord's role may depend on the chord after it
/// (a tonic six-four before V is cadential), which is read only if it begins within the look-ahead.
fn chart_score(events: &[ChordEvent], i: usize) -> i32 {
    let (from, to) = (&events[i - 1], &events[i]);
    if from.label.key != to.label.key {
        return 0;
    }
    let from_role = role_of(&from.label, heard_next(events, i - 1));
    let to_role = role_of(&to.label, heard_next(events, i));
    match is_syntactic((&from.label, from_role), (&to.label, to_role)) {
        Some(true) => 1,
        Some(false) => -1,
        None => 0,
    }
}

fn heard_next(events: &[ChordEvent], i: usize) -> Option<&Label> {
    let next = events.get(i + 1)?;
    (next.onset <= events[i].onset + LOOKAHEAD).then_some(&next.label)
}

fn root_motion_score(from: &Label, to: &Label) -> i32 {
    let up = (12 + pitch_class(to.root) as i32 - pitch_class(from.root) as i32) % 12;
    match up {
        5 | 1 | 2 | 8 | 9 => 1,
        0 | 6 => 0,
        _ => -1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::Key;

    fn c_major(root: &str, quality: Quality) -> Option<Label> {
        let tpc = tpc_from_name(root).unwrap();
        Some(Label::new(Key::parse("C", "major").unwrap(), None, Chord::new(tpc, quality), tpc))
    }

    fn scores(labels: &[Option<Label>], scoring: Scoring) -> Vec<i32> {
        move_scores(&chord_events(labels), scoring)
    }

    #[test]
    fn repeated_frames_make_one_chord() {
        let labels = [c_major("C", Quality::Major), c_major("C", Quality::Major), None];
        assert_eq!(chord_events(&labels).len(), 1);
    }

    #[test]
    fn the_chart_rewards_ii_v_i_and_penalizes_v_iv() {
        let (i, ii) = (c_major("C", Quality::Major), c_major("D", Quality::Minor));
        let (iv, v) = (c_major("F", Quality::Major), c_major("G", Quality::Major));
        assert_eq!(scores(&[i, ii, v, i, v, iv], Scoring::Chart), vec![0, 1, 1, 1, 1, -1]);
    }

    #[test]
    fn root_motion_rewards_a_fifth_down_and_penalizes_a_step_down() {
        let (iv, v, vi) =
            (c_major("F", Quality::Major), c_major("G", Quality::Major), c_major("A", Quality::Minor));
        assert_eq!(scores(&[v, vi, v, iv], Scoring::RootMotion), vec![0, 1, -1, -1]);
    }
}
