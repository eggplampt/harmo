//! Lists, for each piece, the runs of frames over which the main analyst's label and the
//! first-ranked reading's label both stay the same, so that tallies over keys and chords can be made outside.

use crate::bench::oracle;
use crate::bench::runner::{BenchPiece, EvalConfig, top_frames};
use crate::engine::ruleset::RuleSet;
use crate::engine::search::analyze;
use crate::theory::label::Label;
use rayon::prelude::*;
use serde::Serialize;

/// One label as the probe writes it.
#[derive(Clone, Debug, Serialize)]
pub struct LabelRecord {
    /// The key's tonic on the line of fifths, and its mode.
    pub tonic: i32,
    pub minor: bool,
    /// The tonicized key's tonic on the line of fifths, if the chord is applied.
    pub tonicized: Option<i32>,
    pub root: i32,
    pub quality: String,
    pub inversion: u8,
    pub figure: String,
}

/// One run of frames with one analyst label and one label of the reading ranked first.
#[derive(Clone, Debug, Serialize)]
pub struct RunRecord {
    pub piece: String,
    pub sets: Vec<String>,
    pub start: usize,
    pub end: usize,
    pub expert: Option<LabelRecord>,
    pub engine: Option<LabelRecord>,
}

pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<RunRecord> {
    pieces.par_iter().flat_map_iter(|piece| probe_piece(piece, rules, config)).collect()
}

fn probe_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> Vec<RunRecord> {
    oracle::install(piece);
    let analysis = analyze(&piece.slices, rules, &config.engine);
    let top = top_frames(&analysis, piece);
    let main = &piece.analyses[0].1;
    let mut records = Vec::new();
    let mut start = 0;
    for frame in 1..=main.len() {
        if frame < main.len() && main[frame] == main[start] && top[frame] == top[start] {
            continue;
        }
        records.push(RunRecord {
            piece: piece.id.clone(),
            sets: piece.sets.clone(),
            start,
            end: frame,
            expert: main[start].as_ref().map(record),
            engine: top[start].as_ref().map(record),
        });
        start = frame;
    }
    records
}

fn record(label: &Label) -> LabelRecord {
    LabelRecord {
        tonic: label.key.tonic,
        minor: label.key.mode == crate::theory::key::Mode::Minor,
        tonicized: label.tonicized.map(|k| k.tonic),
        root: label.root,
        quality: format!("{:?}", label.quality),
        inversion: label.inversion,
        figure: label.figure(),
    }
}
