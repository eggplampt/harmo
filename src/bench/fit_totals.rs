//! Each rule's total along two paths of a piece, for fitting the rule weights together:
//! the first-ranked reading's path, and the best path
//! that reads as the main expert does wherever the rules can write the expert's label.
//! With a cost, the first path is instead the best when each slice read as the expert reads it is charged,
//! the path a margin-based fit compares with the expert's.
//! The second path comes from a search with the oracle's `full` mode at a large weight,
//! rescored without the oracle, so that both paths are scored by the same rules.

use super::metrics::is_exact_match;
use super::oracle;
use super::runner::{BenchPiece, EvalConfig, hypothesis_frames};
use crate::engine::path_score::{path_layers, path_of, rule_scores};
use crate::engine::ruleset::RuleSet;
use crate::engine::search::{Analysis, analyze};
use rayon::prelude::*;
use serde::Serialize;
use std::collections::BTreeMap;

/// The rules that score both paths, the rules whose search gives the path compared with the expert's
/// (the base rules, or with a cost for reading as the expert reads), and the rules that find the expert's path.
#[derive(Clone, Copy)]
pub struct FitRules<'a> {
    pub base: &'a RuleSet,
    pub top: &'a RuleSet,
    pub constrained: &'a RuleSet,
}

/// One path's score under the base rules, its frames that match the expert's label, and each rule's total.
#[derive(Clone, Debug, Default, Serialize)]
pub struct PathTotals {
    pub score: f32,
    pub right: usize,
    pub rules: BTreeMap<&'static str, f32>,
}

/// One piece's two paths.
#[derive(Clone, Debug, Serialize)]
pub struct PieceTotals {
    pub piece: String,
    pub sets: Vec<String>,
    /// Frames the main expert labels.
    pub frames: usize,
    /// The compared path's score as the search ranked it, to check the rescoring against.
    pub ranked_score: f32,
    /// The path ranked first at the end, or with `--cost` the best path once reading as the expert costs that much.
    #[serde(rename = "ranked_first")]
    pub top: PathTotals,
    pub expert: PathTotals,
}

pub fn probe(pieces: &[BenchPiece], rules: FitRules, config: &EvalConfig) -> Vec<PieceTotals> {
    pieces.par_iter().map(|piece| probe_piece(piece, rules, config)).collect()
}

fn probe_piece(piece: &BenchPiece, rules: FitRules, config: &EvalConfig) -> PieceTotals {
    oracle::install(piece);
    let top = analyze(&piece.slices, rules.top, &config.engine);
    let expert = analyze(&piece.slices, rules.constrained, &config.engine);
    PieceTotals {
        piece: piece.id.clone(),
        sets: piece.sets.clone(),
        frames: piece.analyses[0].1.iter().flatten().count(),
        ranked_score: top.settled.first().map_or(0.0, |&(_, score)| score),
        top: path_totals(piece, &top, rules.base),
        expert: path_totals(piece, &expert, rules.base),
    }
}

/// Scores the hypothesis ranked first at the end of `analysis` with `rules`, rule by rule.
fn path_totals(piece: &BenchPiece, analysis: &Analysis, rules: &RuleSet) -> PathTotals {
    let Some(&(best, _)) = analysis.settled.first() else { return PathTotals::default() };
    let path = path_of(analysis, &piece.slices, best);
    let layers = path_layers(&path, (&piece.slices, &analysis.layers.pitch));
    let totals = rule_scores((&layers, &piece.slices), rules, &path, (0, path.len()));
    let main = &piece.analyses[0].1;
    let frames = hypothesis_frames(analysis, piece, best, main.len());
    let is_right = |(truth, label): (&Option<_>, &Option<_>)| match (truth, label) {
        (Some(truth), Some(label)) => is_exact_match(label, truth),
        _ => false,
    };
    PathTotals {
        score: totals.values().sum(),
        right: main.iter().zip(&frames).filter(|&pair| is_right(pair)).count(),
        rules: totals,
    }
}
