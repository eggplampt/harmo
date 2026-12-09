//! The round 17 bass probe on the frames where two analysts hear the same chord in different
//! inversions: which analyst's bass sounds lowest, and why the engine does not hold the other's.

use super::probe_bass::{SiteFinder, SpanRecord, corpus_of, load_score};
use super::probe_bass_features::features;
use super::probe_bass_search::{chord_held, now_inversion};
use super::probe_bass_texture::Parts;
use super::runner::{BenchPiece, EvalConfig, now_frames};
use crate::bench::manifest::Manifest;
use crate::diagnose::disagreement_class::{DisagreementClass, classify_disagreement};
use crate::diagnose::piece_context::PieceContext;
use crate::diagnose::piece_errors::describe;
use crate::engine::ruleset::RuleSet;
use crate::pitch::pitch_class;
use crate::theory::label::Label;
use rayon::prelude::*;
use std::collections::BTreeMap;

pub fn probe(
    pieces: &[BenchPiece],
    rules: &RuleSet,
    config: &EvalConfig,
    manifest: &Manifest,
) -> Vec<SpanRecord> {
    let paired = pieces.par_iter().filter(|p| p.analyses.len() >= 2);
    paired.flat_map(|p| probe_piece(p, rules, config, manifest)).collect()
}

fn probe_piece(
    piece: &BenchPiece,
    rules: &RuleSet,
    config: &EvalConfig,
    manifest: &Manifest,
) -> Vec<SpanRecord> {
    let Some(score) = load_score(manifest, &piece.id) else { return vec![] };
    let context = PieceContext::new(piece, rules, config);
    let labels = [&piece.analyses[0].1, &piece.analyses[1].1];
    let pair = |f: usize| Some((labels[0][f]?, labels[1][f]?));
    let differs = |f: usize| {
        pair(f).is_some_and(|(a, b)| classify_disagreement(&a, &b) == DisagreementClass::Inversion)
    };
    let finders = labels.map(|l| SiteFinder::new(&context, l));
    let now = now_frames(&context.analysis, piece, labels[0].len(), config);
    let parts = Parts::new(&score);
    let mut records = Vec::new();
    for ((start, end), _, segment) in finders[0].groups(differs) {
        let ((a, b), top) = (pair(start).unwrap(), context.top[start].unwrap());
        let same = |l: &Label| l.root == top.root && l.quality == top.quality && l.inversion == top.inversion;
        let (matched, missing) = if same(&a) {
            ("main", 1)
        } else if same(&b) {
            ("other", 0)
        } else {
            ("neither", 1)
        };
        let label = [a, b][missing];
        let site = finders[missing].site((label, finders[missing].run_of(start)), (top, segment));
        let mut found: BTreeMap<_, _> = features(&site, &parts).into_iter().collect();
        found.insert("top matches", matched.into());
        found.insert("lowest at disagreement onset", onset_bass(piece, &context, start, (a, b)));
        found.insert("missing chord in beam", chord_held(&context, (missing, start), &label, config));
        found.insert("at the time", now_inversion(now[start].as_ref(), &label, &top));
        records.push(SpanRecord {
            kind: "disagreement",
            piece: piece.id.clone(),
            corpus: corpus_of(piece),
            measure: context.measure_of(start),
            expert: format!("{} | {}", describe(Some(&a)), describe(Some(&b))),
            engine: describe(Some(&top)),
            frames: end - start,
            uncredited: end - start,
            features: found,
        });
    }
    records
}

/// Names whose bass is the lowest note where the disagreement begins: the main analyst's or the other's.
fn onset_bass(piece: &BenchPiece, context: &PieceContext, frame: usize, (a, b): (Label, Label)) -> String {
    let slice = &piece.slices[context.frame_slices[frame]];
    let class = match slice.bass().map(|n| pitch_class(n.tpc)) {
        None => "rest",
        Some(pc) if pc == pitch_class(a.bass()) => "main analyst's bass",
        Some(pc) if pc == pitch_class(b.bass()) => "other analyst's bass",
        Some(_) => "neither",
    };
    class.into()
}
