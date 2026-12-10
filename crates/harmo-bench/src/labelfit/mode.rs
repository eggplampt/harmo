//! Finds runs of labels whose chords belong to the other mode than the key the analysis names.
//!
//! A chord fits a mode when all its tones lie in that mode's scale:
//! the major scale, or natural minor with the leading tone added.
//! Chords that fit both modes, such as V and viio, and chromatic chords, such as applied chords
//! and augmented sixths, say nothing about the mode.
//! A few borrowed chords inside a key are ordinary mixture, so a run is reported only when no chord
//! of the named mode interrupts it and it includes the other mode's tonic triad and another of its chords,
//! as when an analysis keeps "g:" over I, IV and vi after G major has returned.
//! Moving such a run to the parallel key leaves every chord, and so its fit, unchanged.

use super::piece::{LabelSpan, PieceFit};
use harmo::theory::key::Mode;
use serde::Serialize;

/// The fewest labels of the other mode for a run to be reported.
const MINIMUM_OTHER_MODE_LABELS: usize = 3;
/// The fewest distinct roots among them: a major tonic alone, as at the end of a piece in minor,
/// does not make a passage in the other mode.
const MINIMUM_OTHER_MODE_ROOTS: usize = 2;

/// Tones of each mode's scale, in fifths above the tonic.
const MAJOR_SCALE: [i32; 7] = [-1, 0, 1, 2, 3, 4, 5];
/// Natural minor plus the leading tone, which minor keys' V and viio use.
const MINOR_SCALE: [i32; 8] = [-4, -3, -2, -1, 0, 1, 2, 5];
/// The third above the tonic in each mode, in fifths.
const MAJOR_THIRD: i32 = 4;
const MINOR_THIRD: i32 = -3;

/// Which modes of the label's key a chord belongs to.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ModeFit {
    /// Only the mode the analysis names.
    Named,
    /// Only the parallel mode.
    Other,
    /// Both modes, or neither.
    Neutral,
}

#[derive(Clone, Debug, Serialize)]
pub struct ModeRun {
    pub piece: String,
    pub analyst: String,
    /// The key the labels name, such as "g", and its parallel, such as "G".
    pub key: String,
    pub parallel: String,
    pub first_measure: String,
    pub last_measure: String,
    pub labels: usize,
    pub other_mode_labels: usize,
    /// The distinct figures of the other mode's chords, in order of first appearance.
    pub figures: Vec<String>,
    pub frames: f64,
}

/// Returns the runs of at least `minimum_frames` frames whose labels use only chords of the other mode,
/// or chords shared by both, and include the other mode's tonic triad and another of its chords.
pub fn find_mode_runs(piece: &PieceFit, minimum_frames: f64) -> Vec<ModeRun> {
    let fits: Vec<ModeFit> = piece.spans.iter().map(mode_fit).collect();
    let mut runs = Vec::new();
    let mut first = 0;
    for index in 1..=piece.spans.len() {
        let breaks = index == piece.spans.len()
            || fits[index] == ModeFit::Named
            || piece.spans[index].label.key != piece.spans[first].label.key;
        if breaks {
            runs.extend(describe_run(piece, &fits, (first, index)));
            first = if index < fits.len() && fits[index] == ModeFit::Named { index + 1 } else { index };
        }
    }
    runs.retain(|r: &ModeRun| r.frames >= minimum_frames);
    runs
}

/// Describes the labels from `start` up to `end`, trimmed to the first and last of the other mode,
/// if they make a run.
fn describe_run(piece: &PieceFit, fits: &[ModeFit], (start, end): (usize, usize)) -> Option<ModeRun> {
    let others: Vec<usize> = (start..end.min(fits.len())).filter(|i| fits[*i] == ModeFit::Other).collect();
    let (&first, &last) = (others.first()?, others.last()?);
    let spans = &piece.spans[first..=last];
    let mut roots: Vec<_> = others.iter().map(|i| piece.spans[*i].label.root).collect();
    roots.sort();
    roots.dedup();
    let is_run = others.len() >= MINIMUM_OTHER_MODE_LABELS
        && roots.len() >= MINIMUM_OTHER_MODE_ROOTS
        && spans.iter().any(is_other_tonic);
    if !is_run {
        return None;
    }
    let mut figures: Vec<String> = Vec::new();
    for index in &others {
        let figure = piece.spans[*index].label.figure();
        if !figures.contains(&figure) {
            figures.push(figure);
        }
    }
    let key = spans[0].label.key;
    let parallel = harmo::theory::key::Key::new(key.tonic, other(key.mode));
    Some(ModeRun {
        piece: piece.id.clone(),
        analyst: piece.analyst.clone(),
        key: key.name(),
        parallel: parallel.name(),
        first_measure: spans[0].measure_name(),
        last_measure: spans[spans.len() - 1].measure_name(),
        labels: spans.len(),
        other_mode_labels: others.len(),
        figures,
        frames: spans.iter().map(LabelSpan::frames).sum(),
    })
}

fn mode_fit(span: &LabelSpan) -> ModeFit {
    let intervals = || span.pitches.iter().map(|p| p - span.label.key.tonic);
    let in_major = intervals().all(|i| MAJOR_SCALE.contains(&i));
    let in_minor = intervals().all(|i| MINOR_SCALE.contains(&i));
    let named = span.label.key.mode;
    match (in_major, in_minor) {
        (true, false) if named == Mode::Major => ModeFit::Named,
        (true, false) => ModeFit::Other,
        (false, true) if named == Mode::Minor => ModeFit::Named,
        (false, true) => ModeFit::Other,
        _ => ModeFit::Neutral,
    }
}

/// Reports whether the label is the tonic triad or seventh chord of the parallel key.
fn is_other_tonic(span: &LabelSpan) -> bool {
    let key = span.label.key;
    let third = if key.mode == Mode::Major { MINOR_THIRD } else { MAJOR_THIRD };
    span.label.tonicized.is_none()
        && span.label.root == key.tonic
        && span.pitches.contains(&(key.tonic + third))
}

fn other(mode: Mode) -> Mode {
    match mode {
        Mode::Major => Mode::Minor,
        Mode::Minor => Mode::Major,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bench::groundtruth::PlacedHarmony;
    use harmo::pitch::tpc_from_name;
    use harmo::score::model::{Measure, Score};
    use harmo::theory::chord::{Chord, Quality};
    use harmo::theory::key::Key;
    use harmo::theory::label::Label;

    /// One label per 4/4 bar in G minor, each a triad given by its root and quality, over an empty score.
    fn labeled_in_g_minor(chords: &[(&str, Quality)]) -> PieceFit {
        let key = Key::parse("G", "minor").unwrap();
        let harmony = |(bar, (root, quality)): (usize, &(&str, Quality))| {
            let chord = Chord::new(tpc_from_name(root).unwrap(), *quality);
            PlacedHarmony {
                time: 4.0 * bar as f64,
                label: Some(Label::new(key, None, chord, chord.root)),
                is_excluded: false,
                is_beyond_bar: false,
                measure: bar as i64 + 1,
                measure_suffix: String::new(),
                pitches: chord.members().collect(),
                cadence: None,
                is_phrase_end: false,
                is_dcml_phrase_end: false,
            }
        };
        let measure = |bar: usize| Measure {
            number: (bar + 1).to_string(),
            start: 4.0 * bar as f64,
            duration: 4.0,
            beats: 4,
            beat_type: 4,
        };
        let score = Score { measures: (0..chords.len()).map(measure).collect(), ..Score::default() };
        let harmonies: Vec<PlacedHarmony> = chords.iter().enumerate().map(harmony).collect();
        PieceFit::new(("piece".into(), "main".into(), vec![]), &score, &harmonies)
    }

    const MAJOR_PASSAGE: [(&str, Quality); 5] = [
        ("G", Quality::Major),
        ("C", Quality::Major),
        ("D", Quality::Major),
        ("E", Quality::Minor),
        ("G", Quality::Major),
    ];

    #[test]
    fn major_chords_labeled_in_minor_make_a_run() {
        let runs = find_mode_runs(&labeled_in_g_minor(&MAJOR_PASSAGE), 32.0);
        assert_eq!(runs.first().map(|r| r.other_mode_labels), Some(4));
    }

    #[test]
    fn a_chord_of_the_named_mode_breaks_the_run() {
        let mut chords = MAJOR_PASSAGE.to_vec();
        chords[2] = ("C", Quality::Minor);
        assert!(find_mode_runs(&labeled_in_g_minor(&chords), 32.0).is_empty());
    }

    #[test]
    fn borrowed_chords_without_the_other_tonic_are_mixture() {
        let chords =
            [("C", Quality::Major), ("E", Quality::Minor), ("C", Quality::Major), ("D", Quality::Major)];
        assert!(find_mode_runs(&labeled_in_g_minor(&chords), 32.0).is_empty());
    }

    #[test]
    fn a_major_tonic_alone_is_not_a_run() {
        let chords = [("G", Quality::Major); 4];
        assert!(find_mode_runs(&labeled_in_g_minor(&chords), 32.0).is_empty());
    }
}
