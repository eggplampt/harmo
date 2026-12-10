//! A rule about the chord over a bass passing by step between two positions of the same triad.

use super::sources::KOSTKA_PAYNE_ALMEN_2023;
use crate::engine::chord_hooks::{ChordHook, ChordTransitionContext};
use crate::engine::finding::{Explainer, Finding, Recorder, Silent};
use crate::engine::model::ChordSegment;
use crate::engine::rule::{Citation, Hook, Principle, Rule, Topic};
use crate::pitch::tpc_name;
use crate::score::slicing::Slice;
use crate::theory::chord::{Chord, Quality};

pub const RULES: &[Rule] = &[Rule {
    id: "chord.passing_chord",
    location: concat!(file!(), ":", line!()),
    topic: Topic::Chord,
    summary: "Where the bass passes by step from the root of a major or minor triad to its third, or from \
              its third to its root, and the triad returns over the third bass note, the chord over the \
              passing bass is most often the leading-tone triad in first inversion (vii°6), which prolongs \
              the triad around it. So where the passing bass is the second degree of the triad's key and \
              the fifth of a triad built on it has not sounded, the reading of that triad in root \
              position (ii without its fifth) costs, and vii°6, whose root is the silent note, competes.",
    citations: &[
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 102 (the most common use of vii° is to prolong a tonic triad by appearing in first \
                      inversion between two positions of the tonic triad: I–vii°6–I6 or I6–vii°6–I)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 188 (in I–vii°6–I6 the bass note of the vii°6 is a passing tone that connects two \
                      positions of the tonic triad)",
        },
    ],
    principles: &[Principle {
        about: "passing_chord",
        text: "Between two positions of the same triad, a bass passing by step through the second degree \
               most often carries vii°6, a passing chord that prolongs the triad around it.",
        citation: 0,
        pages: "p. 102",
    }],
    explainers: &[Explainer::ChordTransition(assess_passing_chord)],
    default_weight: 1.0,
    params: &[],
    hooks: &[Hook::Chord(ChordHook::Transition(passing_chord))],
}];

/// The root of the triad on the second degree, in fifths above the root of the triad it passes between.
const SECOND_DEGREE: i32 = 2;
/// The index of a triad's fifth among its members (root, third, fifth).
const FIFTH: usize = 2;
/// The largest step between two bass notes, in semitones.
const LARGEST_STEP: i32 = 2;

fn passing_chord(context: &ChordTransitionContext, params: &[f64]) -> f32 {
    assess_passing_chord(context, params, &mut Silent)
}

/// Scores a transition as `passing_chord` does, and records the three basses and the silent fifth.
pub fn assess_passing_chord<R: Recorder>(
    context: &ChordTransitionContext,
    _: &[f64],
    recorder: &mut R,
) -> f32 {
    let triad = context.next;
    if !context.previous.is_some_and(|m| is_second_degree_triad(m, triad)) {
        return 0.0;
    }
    let Some((middle, first)) = passing_run(context.history.segments(), triad) else { return 0.0 };
    if middle.has_heard_member(FIFTH) {
        return 0.0;
    }
    let Some(last_bass) = context.slice.bass() else { return 0.0 };
    let slices = context.history.slices;
    let last_at = slices.partition_point(|s| s.start < context.slice.start);
    let Some(first_at) = last_lowest_note(&slices[..middle.start as usize], first.start as usize) else {
        return 0.0;
    };
    let Some(middle_at) = locate(&slices[..last_at], &middle) else { return 0.0 };
    let [first_bass, middle_bass] = [first_at, middle_at].map(|(slice, index)| &slices[slice].notes[index]);
    let is_passing = is_root_or_third(triad, first_bass.tpc)
        && is_root_or_third(triad, last_bass.tpc)
        && first_bass.tpc != last_bass.tpc
        && moves_by_step_one_way([first_bass.midi, middle_bass.midi, last_bass.midi]);
    if !is_passing {
        return 0.0;
    }
    if R::ON {
        let finding = Finding::new("passing_chord", -1.0)
            .at(middle.start as usize)
            .value("triad", tpc_name(triad.root))
            .value("silent_fifth", middle.chord.members().nth(FIFTH).map(tpc_name))
            .note(first_at.0, first_at.1, "first_bass")
            .note(middle_at.0, middle_at.1, "passing_bass")
            .note(last_at, 0, "last_bass");
        recorder.record(finding);
    }
    -1.0
}

/// Returns the run of segments holding a root-position triad on the second degree that ends the history,
/// as one segment that heard every member they heard, and the segment before the run if it holds the triad.
/// A chord restated over the same bass is one passing chord.
fn passing_run(
    mut segments: impl Iterator<Item = ChordSegment>,
    triad: Chord,
) -> Option<(ChordSegment, ChordSegment)> {
    let mut run = segments.next()?;
    for segment in segments {
        if !is_second_degree_triad(&segment, triad) {
            return (segment.chord == triad).then_some((run, segment));
        }
        run = ChordSegment { members_heard: run.members_heard | segment.members_heard, ..segment };
    }
    None
}

fn is_root_or_third(triad: Chord, tpc: i32) -> bool {
    matches!(triad.quality, Quality::Major | Quality::Minor) && matches!(triad.member_index(tpc), Some(0 | 1))
}

/// Reports whether the segment holds a minor or diminished triad in root position
/// on the second degree above the triad's root.
fn is_second_degree_triad(segment: &ChordSegment, triad: Chord) -> bool {
    let chord = segment.chord;
    matches!(chord.quality, Quality::Minor | Quality::Diminished)
        && chord.root == triad.root + SECOND_DEGREE
        && segment.bass_tpc() == chord.root
}

/// Reports whether three bass notes, as MIDI numbers, move by step in one direction.
fn moves_by_step_one_way([first, middle, last]: [i32; 3]) -> bool {
    let (into, out) = (middle - first, last - middle);
    let is_step = |interval: i32| (1..=LARGEST_STEP).contains(&interval.abs());
    is_step(into) && is_step(out) && into.signum() == out.signum()
}

/// Returns the slice and note index of the lowest note of the last slice from `first` on that sounds any.
fn last_lowest_note(slices: &[Slice], first: usize) -> Option<(usize, usize)> {
    (first..slices.len()).rev().find(|&i| !slices[i].notes.is_empty()).map(|i| (i, 0))
}

/// Returns the slice and note index where a segment's bass note first sounds among the slices given.
fn locate(slices: &[Slice], segment: &ChordSegment) -> Option<(usize, usize)> {
    let (midi, _) = segment.bass.note?;
    (segment.start as usize..slices.len())
        .find_map(|i| Some((i, slices[i].notes.iter().position(|n| n.midi == midi)?)))
}

#[cfg(test)]
#[path = "chord_passing_chord_tests.rs"]
mod tests;
