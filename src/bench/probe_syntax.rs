//! Probe for round 13: whether the analyst's reading of a sustained wrong-key run is more syntactic,
//! chord to chord, than the first-ranked reading's, and how the analysts and the engine read cadential six-fours
//! and cadences. Not part of the benchmark.

use super::frames::FRAME;
use super::probe_evidence::{SUSTAINED_BARS, mean_bar, wrong_runs};
use super::probe_syntax_cadences::{CadenceConfusion, cadence_confusions};
use super::probe_syntax_roles::{Role, is_root_dominant, is_root_tonic, is_syntactic, role_of};
use super::probe_syntax_six_four::{SixFourEvent, six_four_events};
use super::runner::{BenchPiece, EvalConfig, top_frames};
use crate::diagnose::key_relation::relate_keys;
use crate::engine::ruleset::RuleSet;
use crate::engine::search::analyze;
use crate::score::meter::metric_level;
use crate::score::slicing::measure_at;
use crate::theory::key::Key;
use crate::theory::label::Label;
use rayon::prelude::*;
use serde::Serialize;

/// What the probe finds in one piece.
#[derive(Serialize, Default)]
pub struct PieceSyntax {
    pub runs: Vec<RunSyntax>,
    pub six_fours: Vec<SixFourEvent>,
    pub cadences: Vec<CadenceConfusion>,
}

/// One sustained wrong-key run, with the analyst's and the first-ranked reading's chords over it.
#[derive(Serialize)]
pub struct RunSyntax {
    pub piece: String,
    pub corpus: String,
    pub measure: String,
    pub frames: usize,
    pub relation: &'static str,
    /// stays (the engine keeps the analyst's previous key), leaves (the analyst keeps the key the
    /// engine leaves), other, or opening, as in `probe-evidence`.
    pub class: &'static str,
    pub expert_key: String,
    pub engine_key: String,
    pub expert: SideSyntax,
    pub engine: SideSyntax,
}

/// How syntactic one reading of a run is.
#[derive(Serialize, Default)]
pub struct SideSyntax {
    pub roles: Vec<&'static str>,
    pub figures: Vec<String>,
    pub chords: usize,
    /// Chords off the chart of progressions.
    pub other: usize,
    /// Moves between two chords on the chart, and those of them against it.
    pub moves: usize,
    pub retrogressions: usize,
    /// Root-position V to root-position I.
    pub arrivals: usize,
    /// Such arrivals on a beat at least as strong as the dominant's onset, and on a downbeat or mid-bar beat.
    pub cadential: usize,
    /// Cadential arrivals whose dominant follows a pre-dominant.
    pub complete: usize,
}

pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<PieceSyntax> {
    pieces.par_iter().map(|p| probe_piece(p, rules, config)).collect()
}

fn probe_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> PieceSyntax {
    let analysis = analyze(&piece.slices, rules, &config.engine);
    let top = top_frames(&analysis, piece);
    let expert = &piece.analyses[0].1;
    let sustained = (SUSTAINED_BARS * mean_bar(piece) / FRAME).round() as usize;
    let runs = wrong_runs(expert, &top)
        .into_iter()
        .filter(|&(start, end)| end - start >= sustained)
        .map(|run| run_syntax(piece, expert, &top, run))
        .collect();
    PieceSyntax {
        runs,
        six_fours: six_four_events(piece, &top),
        cadences: cadence_confusions(piece, &analysis, config),
    }
}

pub fn corpus_of(piece: &BenchPiece) -> String {
    piece.sets.iter().find(|s| s.starts_with("tune-")).cloned().unwrap_or_default()
}

fn run_syntax(
    piece: &BenchPiece,
    expert: &[Option<Label>],
    top: &[Option<Label>],
    (start, end): (usize, usize),
) -> RunSyntax {
    let (truth, engine) = (expert[start].unwrap(), top[start].unwrap());
    let measure = measure_at(&piece.measures, start as f64 * FRAME);
    RunSyntax {
        piece: piece.id.clone(),
        corpus: corpus_of(piece),
        measure: piece.measures.get(measure).map_or("?".into(), |m| m.number.clone()),
        frames: end - start,
        relation: relate_keys(&truth, &engine).name(),
        class: class_of(expert, start, (truth.key, engine.key)),
        expert_key: truth.key.name(),
        engine_key: engine.key.name(),
        expert: side_syntax(piece, &chord_events(expert, start, end)),
        engine: side_syntax(piece, &chord_events(top, start, end)),
    }
}

fn class_of(expert: &[Option<Label>], start: usize, (truth, engine): (Key, Key)) -> &'static str {
    match expert[..start].iter().rev().find_map(|l| l.map(|l| l.key)) {
        None => "opening",
        Some(before) if before == engine => "stays",
        Some(before) if before == truth => "leaves",
        _ => "other",
    }
}

/// The chords of a reading from `start` to `end` as (onset frame, label), and the chord that
/// follows them in the same key, if any, which is read only to tell the role of the last.
pub fn chord_events(
    labels: &[Option<Label>],
    start: usize,
    end: usize,
) -> (Vec<(usize, Label)>, Option<Label>) {
    let mut events: Vec<(usize, Label)> = Vec::new();
    for (frame, label) in labels.iter().enumerate().take(end).skip(start) {
        let Some(label) = *label else { continue };
        if events.last().is_none_or(|e| e.1 != label) {
            events.push((frame, label));
        }
    }
    let last = events.last().map(|e| e.1);
    let follower = labels[end.min(labels.len())..]
        .iter()
        .flatten()
        .find(|&&l| Some(l) != last)
        .copied()
        .filter(|l| last.is_some_and(|last| last.key == l.key));
    (events, follower)
}

fn side_syntax(piece: &BenchPiece, (events, follower): &(Vec<(usize, Label)>, Option<Label>)) -> SideSyntax {
    let next = |i: usize| events.get(i + 1).map(|n| &n.1).or(follower.as_ref());
    let roles: Vec<Role> = events.iter().enumerate().map(|(i, e)| role_of(&e.1, next(i))).collect();
    let mut side = SideSyntax {
        roles: roles.iter().map(|r| r.name()).collect(),
        figures: events.iter().map(|e| e.1.figure()).collect(),
        chords: events.len(),
        other: roles.iter().filter(|r| r.level().is_none()).count(),
        ..SideSyntax::default()
    };
    for i in 1..events.len() {
        let (from, to) = ((&events[i - 1].1, roles[i - 1]), (&events[i].1, roles[i]));
        if let Some(fits) = is_syntactic(from, to) {
            side.moves += 1;
            side.retrogressions += usize::from(!fits);
        }
        if is_root_dominant(from.0) && is_root_tonic(to.0) {
            side.arrivals += 1;
            let group = dominant_group_start(&roles, i - 1);
            let strong = level(piece, events[i].0);
            if strong >= 3 && strong >= level(piece, events[group].0) {
                side.cadential += 1;
                side.complete += usize::from(group > 0 && roles[group - 1].level() == Some(2));
            }
        }
    }
    side
}

/// The first chord of the run of dominant-function chords ending at `last`.
fn dominant_group_start(roles: &[Role], last: usize) -> usize {
    let is_dominant = |r: &Role| matches!(r, Role::Dominant | Role::CadentialSixFour);
    (0..=last).rev().take_while(|&i| is_dominant(&roles[i])).last().unwrap_or(last)
}

fn level(piece: &BenchPiece, frame: usize) -> u8 {
    let time = frame as f64 * FRAME;
    let measure = measure_at(&piece.measures, time);
    piece.measures.get(measure).map_or(0, |m| metric_level(m, time - m.start))
}
