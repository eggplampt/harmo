//! Where the engine's first-ranked reading differs from an analyst's labels, judged frame by frame as the bench judges it.

use crate::bench::equivalence::{Credit, ExpertView};
use crate::bench::equivalence_detail::JudgedReading;
use crate::bench::frames::FRAME;
use crate::bench::metrics::is_rn_match;
use crate::theory::label::Label;
use serde::Serialize;

/// A stretch in which the bench's `full` measure counts the engine's first-ranked reading wrong,
/// and in which the analyst's label, the engine's and the judgment stay the same.
/// Times are in quarter notes from the start of the piece.
#[derive(Serialize, PartialEq, Debug)]
pub struct Difference {
    pub start: f64,
    pub end: f64,
    /// The equivalence by which `full eq` counts the engine's reading right all the same, if one does.
    pub credit: Option<&'static str>,
    /// Whether the analyst's label is among the readings the engine offers, as `offered` counts it.
    pub offered: bool,
    /// Whether the engine reads another key than the analyst, as `key` counts it.
    pub key_differs: bool,
}

/// How one frame of the engine's first-ranked reading differs from the analyst's label.
#[derive(Clone, Copy, PartialEq)]
struct FrameDifference {
    expert: Label,
    engine: Option<Label>,
    credit: Option<Credit>,
    offered: bool,
}

/// Returns the stretches in which `top`, the engine's first-ranked reading by frame, does not match the expert's
/// labels, given the readings offered at each frame.
pub fn differences(expert: &ExpertView, top: &[Option<Label>], offered: &[Vec<Label>]) -> Vec<Difference> {
    let reading = JudgedReading::new(top);
    let frames: Vec<Option<FrameDifference>> = (0..expert.labels.len())
        .map(|frame| frame_difference(expert, &reading, offered.get(frame).map_or(&[], Vec::as_slice), frame))
        .collect();
    stretches(&frames)
}

fn frame_difference(
    expert: &ExpertView,
    reading: &JudgedReading,
    offered: &[Label],
    frame: usize,
) -> Option<FrameDifference> {
    let truth = expert.labels[frame]?;
    let engine = reading.labels.get(frame).copied().flatten();
    if engine.is_some_and(|label| is_rn_match(&label, &truth)) {
        return None;
    }
    Some(FrameDifference {
        expert: truth,
        engine,
        credit: expert.credit_in(reading, frame),
        offered: offered.iter().any(|label| is_rn_match(label, &truth)),
    })
}

/// Joins neighboring frames that differ in the same way into stretches.
fn stretches(frames: &[Option<FrameDifference>]) -> Vec<Difference> {
    let mut found = Vec::new();
    let mut start = 0;
    for frame in 1..=frames.len() {
        if frame < frames.len() && frames[frame] == frames[start] {
            continue;
        }
        if let Some(difference) = frames[start] {
            found.push(Difference {
                start: start as f64 * FRAME,
                end: frame as f64 * FRAME,
                credit: difference.credit.map(Credit::name),
                offered: difference.offered,
                key_differs: difference.engine.is_none_or(|engine| engine.key != difference.expert.key),
            });
        }
        start = frame;
    }
    found
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::bench::equivalence::{Equivalences, ExpertEquivalents, FrameSounds, Judging};
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::Key;

    /// A major triad in root position, read as a chord of C major.
    pub fn label(root: &str) -> Label {
        chord(root, Quality::Major)
    }

    fn chord(root: &str, quality: Quality) -> Label {
        let root = tpc_from_name(root).unwrap();
        Label::new(Key::parse("C", "major").unwrap(), None, Chord::new(root, quality), root)
    }

    /// Compares an engine reading with an expert's, both given by frame, over silence.
    fn compare(expert: &[Label], engine: &[Label], offered: &[Label]) -> Vec<Difference> {
        let labels: Vec<Option<Label>> = expert.iter().copied().map(Some).collect();
        let sounds = FrameSounds {
            sounding: vec![0; labels.len()],
            lowest: vec![None; labels.len()],
            lowest_midi: vec![[u8::MAX; 12]; labels.len()],
        };
        let equivalents = ExpertEquivalents::new(&labels, &sounds);
        let judging = Judging {
            reach: 0,
            detail_frames: 0,
            pivot_frames: 0,
            equivalences: Equivalences::ALL,
            inversion_heard: false,
        };
        let view = ExpertView { labels: &labels, equivalents: &equivalents, sounds: &sounds, judging };
        let top: Vec<Option<Label>> = engine.iter().copied().map(Some).collect();
        differences(&view, &top, &vec![offered.to_vec(); labels.len()])
    }

    #[test]
    fn a_reading_that_matches_the_expert_has_no_differences() {
        assert_eq!(compare(&[label("C"), label("G")], &[label("C"), label("G")], &[]), []);
    }

    #[test]
    fn frames_that_differ_alike_make_one_stretch() {
        let found =
            compare(&[label("C"), label("G"), label("G")], &[label("C"), label("F"), label("F")], &[]);
        assert_eq!(
            found,
            [Difference { start: 0.125, end: 0.375, credit: None, offered: false, key_differs: false }]
        );
    }

    #[test]
    fn a_stretch_ends_where_the_engine_changes_its_reading() {
        let found = compare(&[label("G"), label("G")], &[label("F"), label("D")], &[]);
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn an_offered_expert_reading_is_marked() {
        let found = compare(&[label("G")], &[label("F")], &[label("G")]);
        assert!(found[0].offered);
    }

    #[test]
    fn a_seventh_beside_the_experts_triad_is_credited() {
        let found = compare(
            &[label("G"), chord("G", Quality::DominantSeventh)],
            &[chord("G", Quality::DominantSeventh); 2],
            &[],
        );
        assert_eq!(found[0].credit, Some("seventh"));
    }
}
