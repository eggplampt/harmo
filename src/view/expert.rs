//! The expert analyses of a corpus piece, compared with the engine's final reading as the bench compares them.

use super::expert_cadences::{ExpertCadences, expert_cadences};
use super::expert_differences::{Difference, differences};
use crate::bench::frames::{FRAME, label_runs_by};
use crate::bench::manifest::{Manifest, ManifestPiece};
use crate::bench::runner::{BenchPiece, EvalConfig, load_pieces, offered_frames, top_frames};
use crate::engine::search::Analysis;
use crate::pitch::tpc_name;
use crate::theory::label::Label;
use serde::Serialize;
use std::path::Path;

/// What the page shows of a piece's expert analyses.
#[derive(Serialize)]
pub struct ExpertOutput {
    /// The corpus piece whose analyses these are.
    pub piece: String,
    /// The main analysis first.
    pub analysts: Vec<AnalystOutput>,
    /// The piece's labeled cadences or phrase endings, if it has any.
    pub cadences: Option<ExpertCadences>,
}

/// One analyst's labels, and where the engine's final reading differs from them.
#[derive(Serialize)]
pub struct AnalystOutput {
    pub name: String,
    /// The stretches that carry one label, in time order. Music the analyst leaves unlabeled has none.
    pub labels: Vec<ExpertLabel>,
    /// The stretches in which the bench's `full` measure counts the engine's final reading wrong.
    pub differences: Vec<Difference>,
}

/// An analyst's label over a stretch of music, in quarter notes from the start of the piece.
#[derive(Serialize)]
pub struct ExpertLabel {
    pub start: f64,
    pub end: f64,
    pub reading: ExpertReading,
}

/// A label as the page names it, in the terms of a reading of the analysis document.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct ExpertReading {
    pub key: String,
    pub figure: String,
    pub chord: String,
    pub root: String,
    pub quality: &'static str,
    pub inversion: u8,
}

impl ExpertReading {
    pub fn of(label: &Label) -> ExpertReading {
        ExpertReading {
            key: label.key.name(),
            figure: label.figure(),
            chord: format!("{}{}", tpc_name(label.root), label.quality.label()),
            root: tpc_name(label.root),
            quality: label.quality.label(),
            inversion: label.inversion,
        }
    }
}

/// Finds the corpus piece whose score is the file at `score`.
pub fn piece_of_score<'a>(manifest: &'a Manifest, score: &Path) -> Option<&'a ManifestPiece> {
    let wanted = score.canonicalize().ok()?;
    let is_wanted = |piece: &&ManifestPiece| {
        manifest.root.join(&piece.score).canonicalize().is_ok_and(|path| path == wanted)
    };
    manifest.pieces.iter().find(is_wanted)
}

/// The engine's reading of a piece, as the comparison needs it.
pub struct EngineReading<'a> {
    pub analysis: &'a Analysis,
    pub config: &'a EvalConfig,
    /// When the phrase endings of the final reading fall, in quarter notes from the start of the piece.
    pub phrase_ends: &'a [f64],
}

/// Loads the expert analyses of a corpus piece and compares the engine's reading of its score with each.
pub fn load_expert(
    manifest: &Manifest,
    entry: &ManifestPiece,
    engine: &EngineReading,
) -> Result<ExpertOutput, String> {
    let (mut pieces, errors) = load_pieces(manifest, &[entry]);
    let piece = pieces.pop().ok_or_else(|| errors.into_iter().map(|(_, error)| error).collect::<String>())?;
    Ok(expert_output(&piece, engine))
}

/// Compares the engine's reading of a piece with each of its expert analyses, frame by frame as the bench does.
pub fn expert_output(piece: &BenchPiece, engine: &EngineReading) -> ExpertOutput {
    let top = top_frames(engine.analysis, piece);
    let offered = offered_frames(engine.analysis, piece, top.len(), engine.config);
    let judging = engine.config.judging();
    let analyst = |(index, (name, labels)): (usize, &(String, Vec<Option<Label>>))| AnalystOutput {
        name: name.clone(),
        labels: expert_labels(labels),
        differences: differences(&piece.expert_view(index, judging), &top, &offered),
    };
    ExpertOutput {
        piece: piece.id.clone(),
        analysts: piece.analyses.iter().enumerate().map(analyst).collect(),
        cadences: expert_cadences(piece, engine),
    }
}

/// Returns the stretches of frames that carry one label.
fn expert_labels(frames: &[Option<Label>]) -> Vec<ExpertLabel> {
    let labeled = |(start, end): (usize, usize)| {
        let reading = ExpertReading::of(frames[start].as_ref()?);
        Some(ExpertLabel { start: start as f64 * FRAME, end: end as f64 * FRAME, reading })
    };
    label_runs_by(frames, |a, b| a == b).into_iter().filter_map(labeled).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::expert_differences::tests::label;

    #[test]
    fn a_label_spans_the_frames_that_carry_it() {
        let labels = expert_labels(&[Some(label("C")), Some(label("C")), Some(label("G")), None]);
        assert_eq!(labels.iter().map(|l| (l.start, l.end)).collect::<Vec<_>>(), [(0.0, 0.25), (0.25, 0.375)]);
    }
}
