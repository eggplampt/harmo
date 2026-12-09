//! Round 17 probe: splits the first-ranked reading's inversion errors, where the analysts agree, by what the
//! score sounds in the bass, where the engine's bass comes from, the texture, the search and the
//! bass rule that decided. Not part of the benchmark.

use super::frames::label_runs;
use super::manifest::Manifest;
use super::metrics::is_exact_match;
use super::probe_bass_embellish::embellishing;
use super::probe_bass_features::{ErrorSite, features, undercut};
use super::probe_bass_search::{chord_held, now_inversion};
use super::probe_bass_texture::Parts;
use super::runner::{BenchPiece, EvalConfig, now_frames};
use crate::diagnose::error_kind::ErrorKind;
use crate::diagnose::piece_context::PieceContext;
use crate::diagnose::piece_errors::{describe, frame_kinds};
use crate::engine::path::settled_segments;
use crate::engine::ruleset::RuleSet;
use crate::score::musicxml::read_score;
use crate::theory::label::Label;
use rayon::prelude::*;
use serde::Serialize;
use std::collections::BTreeMap;

/// One run of inversion-error frames under one analyst's label and one engine segment.
#[derive(Serialize, Clone, Debug)]
pub struct SpanRecord {
    /// "inversion" for an error, "right" for frames the reading ranked first at the end gets right, kept as a control.
    pub kind: &'static str,
    pub piece: String,
    pub corpus: String,
    pub measure: String,
    pub expert: String,
    pub engine: String,
    pub frames: usize,
    /// The frames that are not written differently.
    pub uncredited: usize,
    pub features: BTreeMap<&'static str, String>,
}

pub fn probe(
    pieces: &[BenchPiece],
    rules: &RuleSet,
    config: &EvalConfig,
    manifest: &Manifest,
) -> Vec<SpanRecord> {
    pieces.par_iter().flat_map(|p| probe_piece(p, rules, config, manifest)).collect()
}

/// Names the corpus of a piece: its AugmentedNet module, or "other".
pub fn corpus_of(piece: &BenchPiece) -> String {
    const MODULES: [&str; 7] = ["abc_dcml", "haydnsun", "bps", "mps", "tavern", "wirwtc", "wir"];
    let module = MODULES.iter().find(|m| piece.sets.iter().any(|s| s == &format!("tune-{m}")));
    module.map_or("other".into(), |m| m.to_string())
}

fn probe_piece(
    piece: &BenchPiece,
    rules: &RuleSet,
    config: &EvalConfig,
    manifest: &Manifest,
) -> Vec<SpanRecord> {
    let Some(score) = load_score(manifest, &piece.id) else { return vec![] };
    let context = PieceContext::new(piece, rules, config);
    let kinds = frame_kinds(&context);
    let is_inversion = |f: usize| kinds[f] == Some(ErrorKind::Inversion);
    let main = context.main_frames();
    let view = piece.expert_view(0, config.judging());
    let now = now_frames(&context.analysis, piece, main.len(), config);
    let sites = SiteFinder::new(&context, main);
    let parts = Parts::new(&score);
    let mut records = Vec::new();
    for (frames, expert_run, segment) in sites.groups(is_inversion) {
        let (expert, engine) = (main[frames.0].unwrap(), context.top[frames.0].unwrap());
        let site = sites.site((expert, expert_run), (engine, segment));
        let mut found: BTreeMap<_, _> = features(&site, &parts).into_iter().collect();
        found.insert("expert chord in beam", chord_held(&context, (0, frames.0), &expert, config));
        found.insert("at the time", now_inversion(now[frames.0].as_ref(), &expert, &engine));
        let marks =
            |labels: &[Option<Label>]| embellishing(&piece.slices, &context.frame_slices, labels, frames.0);
        found.insert("embellishing marks, expert's chord", marks(main));
        found.insert("embellishing marks, engine's chord", marks(&context.top));
        let uncredited = (frames.0..frames.1).filter(|&f| view.credit(&engine, f).is_none()).count();
        records.push(SpanRecord {
            kind: "inversion",
            piece: piece.id.clone(),
            corpus: corpus_of(piece),
            measure: context.measure_of(frames.0),
            expert: describe(Some(&expert)),
            engine: describe(Some(&engine)),
            frames: frames.1 - frames.0,
            uncredited,
            features: found,
        });
    }
    records.extend(right_spans(&context, &sites, piece));
    records
}

/// Profiles the spans the reading ranked first at the end gets right where the analysts agree, as a control:
/// how often the analyst's bass is a lower chord tone that undercuts the one struck at the onset.
fn right_spans(context: &PieceContext, sites: &SiteFinder, piece: &BenchPiece) -> Vec<SpanRecord> {
    let main = context.main_frames();
    let is_right = |f: usize| {
        main[f].is_some_and(|m| context.top[f].is_some_and(|t| is_exact_match(&t, &m)))
            && !context.is_disagreement(f)
    };
    let record = |(frames, run, segment): ((usize, usize), usize, usize)| {
        let label = main[frames.0].unwrap();
        let site = sites.site((label, run), (label, segment));
        SpanRecord {
            kind: "right",
            piece: piece.id.clone(),
            corpus: corpus_of(piece),
            measure: context.measure_of(frames.0),
            expert: describe(Some(&label)),
            engine: describe(Some(&label)),
            frames: frames.1 - frames.0,
            uncredited: 0,
            features: BTreeMap::from([("undercut", undercut(&site))]),
        }
    };
    sites.groups(is_right).into_iter().map(record).collect()
}

pub fn load_score(manifest: &Manifest, id: &str) -> Option<crate::score::model::Score> {
    let entry = manifest.pieces.iter().find(|p| p.id == id)?;
    read_score(&manifest.root.join(&entry.score)).ok()
}

/// Finds, for each frame, the analyst's label run and the first-ranked reading's segment that cover it.
pub struct SiteFinder<'a> {
    context: &'a PieceContext<'a>,
    runs: Vec<(usize, usize)>,
    run_of: Vec<usize>,
    segments: Vec<crate::engine::path::SegmentReading>,
    segment_of: Vec<usize>,
}

impl<'a> SiteFinder<'a> {
    pub fn new(context: &'a PieceContext<'a>, labels: &[Option<Label>]) -> SiteFinder<'a> {
        let runs = label_runs(labels);
        let mut run_of = vec![0; labels.len()];
        for (index, &(start, end)) in runs.iter().enumerate() {
            run_of[start..end].fill(index);
        }
        let segments = settled_segments(&context.analysis, &context.piece.slices);
        let covering = |&slice: &usize| segments.iter().rposition(|s| s.slices.0 <= slice).unwrap_or(0);
        let segment_of = context.frame_slices.iter().map(covering).collect();
        SiteFinder { context, runs, run_of, segments, segment_of }
    }

    /// Groups the frames that `keep` accepts into runs of one label run and one segment,
    /// as ((first frame, one past the last), label run, segment).
    pub fn groups(&self, keep: impl Fn(usize) -> bool) -> Vec<((usize, usize), usize, usize)> {
        let key = |f: usize| (self.run_of[f], self.segment_of[f]);
        let mut groups: Vec<((usize, usize), usize, usize)> = Vec::new();
        for frame in (0..self.run_of.len()).filter(|&f| keep(f)) {
            match groups.last_mut() {
                Some(((_, end), run, seg)) if *end == frame && (*run, *seg) == key(frame) => *end += 1,
                _ => groups.push(((frame, frame + 1), key(frame).0, key(frame).1)),
            }
        }
        groups
    }

    /// Returns the label run that covers the frame.
    pub fn run_of(&self, frame: usize) -> usize {
        self.run_of[frame]
    }

    /// Builds the error site of an analyst's label over a label run and the engine's over a segment.
    pub fn site(&self, (expert, run): (Label, usize), (engine, segment): (Label, usize)) -> ErrorSite<'a> {
        let slice_of = &self.context.frame_slices;
        let (start, end) = self.runs[run];
        let reading = &self.segments[segment];
        let heard = self.context.analysis.layers.segment(reading.hypothesis).heard;
        ErrorSite {
            slices: &self.context.piece.slices,
            expert: (expert, (slice_of[start], slice_of[end - 1] + 1)),
            engine: (engine, reading.slices, heard),
        }
    }
}
