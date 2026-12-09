//! Where the engine's first-ranked reading differs from an analyst's labels, judged frame by frame by the bench's
//! practical verdicts.

use crate::bench::equivalence::Credit;
use crate::bench::frames::FRAME;
use crate::bench::practical::{Category, Kind};
use crate::bench::practical_tally::PieceExperts;
use crate::theory::label::Label;
use serde::Serialize;

/// A stretch in which the engine's reading ranked first at the end is not the analyst's label,
/// and in which the analyst's label, the engine's and the verdict stay the same.
/// Times are in quarter notes from the start of the piece.
#[derive(Serialize, PartialEq, Debug)]
pub struct Difference {
    pub start: f64,
    pub end: f64,
    /// The verdict on the engine's reading against this analyst: "written differently", "defensible" or "unexplained".
    pub verdict: &'static str,
    /// Why the reading gets that verdict. For a label written differently, the name of the equivalence, as
    /// `Credit::name` gives it; otherwise the rule that makes it defensible, or what differs in an unexplained label,
    /// as `Kind::id` gives it.
    pub reason: &'static str,
    /// Whether a reading offered at the moment is right, written differently or defensible against this analyst.
    pub acceptable_offered: bool,
}

/// How one frame of the engine's first-ranked reading differs from the analyst's label.
#[derive(Clone, Copy, PartialEq)]
struct FrameDifference {
    expert: Label,
    engine: Option<Label>,
    kind: Kind,
    credit: Option<Credit>,
    acceptable_offered: bool,
}

/// The engine's readings of a piece, by frame: the one ranked first at the end, and those offered.
pub struct FrameReadings<'a> {
    pub top: &'a [Option<Label>],
    pub offered: &'a [Vec<Label>],
}

/// Returns the stretches in which the engine's reading ranked first at the end is not the label of the analyst with
/// the given index, each with its verdict against that analyst.
pub fn differences(
    experts: &PieceExperts,
    analyst: (usize, &[Option<Label>]),
    readings: &FrameReadings,
) -> Vec<Difference> {
    let (index, labels) = analyst;
    let kinds = experts.kinds_against(index, readings.top);
    let credits = experts.credits_against(index, readings.top);
    let acceptable = experts.acceptable_offered_against(index, readings.offered);
    let frame_difference = |frame: usize| {
        let kind = kinds[frame].filter(|kind| *kind != Kind::Exact)?;
        Some(FrameDifference {
            expert: labels[frame]?,
            engine: readings.top.get(frame).copied().flatten(),
            kind,
            credit: credits[frame],
            acceptable_offered: acceptable.get(frame).copied().unwrap_or(false),
        })
    };
    stretches(&(0..labels.len()).map(frame_difference).collect::<Vec<_>>())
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
                verdict: difference.kind.category().name(),
                reason: reason(&difference),
                acceptable_offered: difference.acceptable_offered,
            });
        }
        start = frame;
    }
    found
}

fn reason(difference: &FrameDifference) -> &'static str {
    match (difference.kind.category(), difference.credit) {
        (Category::Rewritten, Some(credit)) => credit.name(),
        _ => difference.kind.id(),
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::bench::equivalence::{ExpertEquivalents, FrameSounds};
    use crate::bench::runner::{BenchPiece, EvalConfig};
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::Key;

    /// A major triad in root position, read as a chord of C major.
    pub fn label(root: &str) -> Label {
        chord("C", root, Quality::Major)
    }

    fn chord(key: &str, root: &str, quality: Quality) -> Label {
        let root = tpc_from_name(root).unwrap();
        Label::new(Key::parse(key, "major").unwrap(), None, Chord::new(root, quality), root)
    }

    /// A piece of silence with one analysis, labelled frame by frame.
    fn piece(expert: &[Label]) -> BenchPiece {
        let labels: Vec<Option<Label>> = expert.iter().copied().map(Some).collect();
        let frames = labels.len();
        let sounds = FrameSounds {
            sounding: vec![0; frames],
            lowest: vec![None; frames],
            lowest_midi: vec![[u8::MAX; 12]; frames],
        };
        BenchPiece {
            id: "silence".into(),
            sets: vec![],
            slices: vec![],
            measures: vec![],
            equivalents: vec![ExpertEquivalents::new(&labels, &sounds)],
            analyses: vec![("main".into(), labels)],
            sounds,
            cadence_labels: None,
            phrase_ends: None,
            second_phrase_ends: None,
            melody: vec![],
            surface: vec![None; frames],
        }
    }

    /// Compares an engine reading with an expert's, both given by frame, over silence.
    fn compare(expert: &[Label], engine: &[Label], offered: &[Label]) -> Vec<Difference> {
        let piece = piece(expert);
        let config = EvalConfig { timing_tolerance: 0.0, ..EvalConfig::default() };
        let experts = PieceExperts::new(&piece, &config);
        let top: Vec<Option<Label>> = engine.iter().copied().map(Some).collect();
        let offered = vec![offered.to_vec(); expert.len()];
        differences(&experts, (0, &piece.analyses[0].1), &FrameReadings { top: &top, offered: &offered })
    }

    #[test]
    fn a_reading_that_matches_the_expert_has_no_differences() {
        assert_eq!(compare(&[label("C"), label("G")], &[label("C"), label("G")], &[]), []);
    }

    #[test]
    fn frames_that_differ_alike_make_one_stretch() {
        let found =
            compare(&[label("C"), label("G"), label("G")], &[label("C"), label("F"), label("F")], &[]);
        assert_eq!((found.len(), found[0].start, found[0].end), (1, 0.125, 0.375));
    }

    #[test]
    fn a_stretch_ends_where_the_engine_changes_its_reading() {
        let found = compare(&[label("G"), label("G")], &[label("F"), label("D")], &[]);
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn an_offered_expert_reading_is_acceptable() {
        let found = compare(&[label("G")], &[label("F")], &[label("G")]);
        assert!(found[0].acceptable_offered);
    }

    #[test]
    fn a_seventh_beside_the_experts_triad_is_written_differently() {
        let seventh = chord("C", "G", Quality::DominantSeventh);
        let found = compare(&[label("G"), seventh], &[seventh; 2], &[]);
        assert_eq!((found[0].verdict, found[0].reason), ("written differently", "seventh"));
    }

    #[test]
    fn a_chord_in_a_remote_key_is_unexplained() {
        let found = compare(&[label("C")], &[chord("F#", "C#", Quality::Major)], &[]);
        assert_eq!(found[0].verdict, "unexplained");
    }
}
