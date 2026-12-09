//! Probe for round 23: what in the music separates the main analyst's short modulations
//! from their tonicizations, and whether the reading ranked first at the end modulates in each.
//! Not part of the benchmark.

use super::area_features::{Features, features};
use super::area_passages::{Departure, Leaving, PassageKind, modulations, tonicizations};
use super::key_areas::key_areas;
use super::piece_context::PieceContext;
use crate::bench::runner::{BenchPiece, EvalConfig};
use crate::engine::ruleset::RuleSet;
use crate::theory::key::Key;
use crate::theory::label::Label;
use rayon::prelude::*;
use serde::Serialize;

/// A passage where the main analyst departs to another key, with its features
/// and whether the reading ranked first at the end and the second analyst take the new key as the local key.
#[derive(Clone, Debug, Serialize)]
pub struct Passage {
    pub piece: String,
    pub corpus: String,
    pub measure: String,
    pub kind: PassageKind,
    pub start: usize,
    pub end: usize,
    pub from: String,
    pub to: String,
    /// Where the analyst's local key goes after the passage, known only once it is over.
    pub leaving: Leaving,
    /// Share of the passage's frames on which the first-ranked reading's local key is the new key.
    pub engine_share: f64,
    pub peer_share: Option<f64>,
    /// Whether the analyst labels a chord in the passage as applied to the new key on a degree other than V or VII.
    pub applies_beyond_dominant: bool,
    pub features: Features,
}

impl Passage {
    /// The frames of the passage.
    pub fn frames(&self) -> u64 {
        (self.end - self.start) as u64
    }

    /// About how many of the passage's frames the reading ranked first at the end gets wrong against the analyst's kind:
    /// those without the new key in a modulation, with it in a tonicization.
    pub fn lost_frames(&self) -> f64 {
        let wrong =
            if self.kind == PassageKind::Modulation { 1.0 - self.engine_share } else { self.engine_share };
        wrong * self.frames() as f64
    }

    /// Whether the reading ranked first at the end takes the new key as the local key over most of the passage.
    pub fn engine_modulates(&self) -> bool {
        self.engine_share >= 0.5
    }

    /// Whether the reading ranked first at the end agrees with the main analyst on modulating or not.
    pub fn engine_is_right(&self) -> bool {
        self.engine_modulates() == (self.kind == PassageKind::Modulation)
    }
}

pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<Passage> {
    let probe_piece = |piece: &BenchPiece| passages(&PieceContext::new(piece, rules, config));
    pieces.par_iter().flat_map(probe_piece).collect()
}

fn passages(context: &PieceContext) -> Vec<Passage> {
    let main = context.main_frames();
    let areas = key_areas(main);
    let mut departures = modulations(&areas);
    departures.extend(tonicizations(main, &areas));
    departures.iter().map(|d| describe(context, d)).collect()
}

fn describe(context: &PieceContext, departure: &Departure) -> Passage {
    let piece = context.piece;
    let peer = piece.analyses.get(1).map(|(_, frames)| share_in(frames, departure, departure.to));
    Passage {
        piece: piece.id.clone(),
        corpus: corpus(&piece.sets),
        measure: context.measure_of(departure.start),
        kind: departure.kind,
        start: departure.start,
        end: departure.end,
        from: departure.from.name(),
        to: departure.to.name(),
        leaving: departure.leaving,
        engine_share: share_in(&context.top, departure, departure.to),
        peer_share: peer,
        applies_beyond_dominant: applies_beyond_dominant(context.main_frames(), departure),
        features: features(context, departure),
    }
}

/// The piece's corpus: the part named in the first of its sets that names a part of another of its sets,
/// such as `abc_dcml` in `tune-abc_dcml`.
pub fn corpus(sets: &[String]) -> String {
    let part = |s: &String| {
        s.split_once('-').filter(|(whole, _)| sets.iter().any(|w| w == whole)).map(|(_, c)| c.to_string())
    };
    sets.iter().find_map(part).unwrap_or_else(|| "?".into())
}

fn applies_beyond_dominant(frames: &[Option<Label>], departure: &Departure) -> bool {
    let is_beyond = |l: &&Label| l.tonicized == Some(departure.to) && !matches!(l.degree.number, 5 | 7);
    frames[departure.start..departure.end].iter().flatten().any(|l| is_beyond(&l))
}

/// Share of the departure's labeled frames on which `frames` has `key` as the local key.
fn share_in(frames: &[Option<Label>], departure: &Departure, key: Key) -> f64 {
    let labeled: Vec<&Label> = frames[departure.start..departure.end].iter().flatten().collect();
    let matching = labeled.iter().filter(|l| l.key == key).count();
    if labeled.is_empty() { 0.0 } else { matching as f64 / labeled.len() as f64 }
}
