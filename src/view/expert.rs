//! The expert analyses of a corpus piece, compared with the engine's first-ranked reading as the bench compares them.

use super::expert_cadences::{ExpertCadences, expert_cadences};
use super::expert_differences::{Difference, FrameReadings, differences};
use crate::bench::frames::{FRAME, label_runs_by};
use crate::bench::manifest::{Manifest, ManifestPiece};
use crate::bench::practical_tally::PieceExperts;
use crate::bench::runner::{BenchPiece, EvalConfig, load_pieces, offered_frames, top_frames};
use crate::engine::search::Analysis;
use crate::pitch::tpc_name;
use crate::theory::label::Label;
use crate::tonicization::{Notation, tonicizations};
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

/// One analyst's labels, and where the engine's first-ranked reading differs from them.
#[derive(Serialize)]
pub struct AnalystOutput {
    pub name: String,
    /// The stretches that carry one label, in time order. Music the analyst leaves unlabeled has none.
    pub labels: Vec<ExpertLabel>,
    /// The stretches of the analyst's labels that turn toward another key within the key around them,
    /// decided as for the engine's reading.
    pub tonicizations: Vec<ExpertTonicization>,
    /// The stretches in which the engine's reading ranked first at the end is not the analyst's label, each with its
    /// practical verdict against the analyst.
    pub differences: Vec<Difference>,
}

/// An analyst's label over a stretch of music, in quarter notes from the start of the piece.
#[derive(Serialize)]
pub struct ExpertLabel {
    pub start: f64,
    pub end: f64,
    pub reading: ExpertReading,
}

/// A stretch of an analyst's labels that tonicizes one key within another.
#[derive(Serialize, PartialEq, Debug)]
pub struct ExpertTonicization {
    pub start: f64,
    pub end: f64,
    /// The key around the stretch.
    pub home: String,
    /// The key that the stretch turns toward.
    pub key: String,
    /// The Roman numeral of the tonicized key's tonic triad in the key around it, such as "V".
    pub degree: String,
    /// True when the analyst writes the stretch in the tonicized key, as a key area entered and left at once
    /// without a confirmation; false when the analyst writes chords applied to it, such as V7/V.
    pub is_key_area: bool,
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
    /// When the phrase endings of the reading ranked first at the end fall, in quarter notes from the start of the piece.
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

/// Compares the engine's reading of a piece with each of its expert analyses, frame by frame by the bench's practical
/// verdicts.
pub fn expert_output(piece: &BenchPiece, engine: &EngineReading) -> ExpertOutput {
    let top = top_frames(engine.analysis, piece);
    let offered = offered_frames(engine.analysis, piece, top.len(), engine.config);
    let experts = PieceExperts::new(piece, engine.config);
    let readings = FrameReadings { top: &top, offered: &offered };
    let analyst = |(index, (name, labels)): (usize, &(String, Vec<Option<Label>>))| AnalystOutput {
        name: name.clone(),
        labels: expert_labels(labels),
        tonicizations: expert_tonicizations(labels),
        differences: differences(&experts, (index, labels), &readings),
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

/// Returns the tonicizations of an analyst's labels, each over the stretches of frames its labels carry.
fn expert_tonicizations(frames: &[Option<Label>]) -> Vec<ExpertTonicization> {
    let labeled = |&(start, end): &(usize, usize)| Some((frames[start]?, start, end));
    let runs: Vec<(Label, usize, usize)> =
        label_runs_by(frames, |a, b| a == b).iter().filter_map(labeled).collect();
    let chords: Vec<Label> = runs.iter().map(|&(label, _, _)| label).collect();
    let described = |tonicization: &crate::tonicization::Tonicization| ExpertTonicization {
        start: runs[tonicization.first].1 as f64 * FRAME,
        end: runs[tonicization.last].2 as f64 * FRAME,
        home: tonicization.home.name(),
        key: tonicization.key.name(),
        degree: tonicization.degree(),
        is_key_area: tonicization.notation == Notation::BriefKeyArea,
    };
    tonicizations(&chords).iter().map(described).collect()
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

    #[test]
    fn a_key_area_the_analyst_enters_and_leaves_at_once_is_a_tonicization_within_the_key_around_it() {
        let in_g = Label { key: crate::theory::key::Key::parse("G", "major").unwrap(), ..label("G") };
        let frames = [Some(label("C")), Some(in_g), Some(in_g), Some(label("C"))];
        let found = expert_tonicizations(&frames);
        assert_eq!(
            found,
            [ExpertTonicization {
                start: 0.125,
                end: 0.375,
                home: "C".to_string(),
                key: "G".to_string(),
                degree: "V".to_string(),
                is_key_area: true,
            }]
        );
    }
}
