//! Lists every reading offered after the first, with its practical verdict, where in the search it was held,
//! how it relates to the first reading, and how well each fits the notes sounding at the moment.

use super::offer_filter::{Candidate, is_held_across_arrival};
use super::offer_pool::OfferPool;
use super::practical::Kind;
use super::practical_tally::PieceExperts;
use super::probe_offers_relation::{is_neighbour, label_relation, source_of, span_at, span_relation};
use super::runner::{BenchPiece, EvalConfig, lagged_slice, offered_holders, slice_values_by_frame};
use super::surface_fit::fit;
use super::surface_split::chord_set;
use crate::engine::chord_hooks::ChordSliceContext;
use crate::engine::history::segment_at;
use crate::engine::model::KeyHypothesisId;
use crate::engine::ruleset::RuleSet;
use crate::engine::search::{Analysis, analyze};
use crate::heard::Heard;
use crate::pitch::pitch_class;
use crate::score::slicing::{Slice, measure_at};
use crate::theory::label::Label;
use rayon::prelude::*;
use serde::Serialize;
use std::collections::BTreeMap;

/// One offered alternative at one slice, with the labelled frames of that slice under one verdict.
#[derive(Debug, Serialize)]
pub struct OfferRecord {
    pub piece: String,
    pub measure: String,
    /// The slice's onset in quarter notes.
    pub time: f64,
    /// The place in the joint list, the first reading being 0.
    pub rank: usize,
    /// The frames that the main expert labels where the slice sounds.
    pub frames: u64,
    pub kind: Kind,
    pub category: &'static str,
    /// The category of the first reading at the same frames.
    pub first_category: &'static str,
    pub source: &'static str,
    pub first_source: &'static str,
    /// How far the alternative's holder scores below the best of the beam.
    pub gap: f32,
    pub label: String,
    pub first: String,
    /// "key", "chord" or "key and chord", and the relation within it.
    pub differs_in: &'static str,
    pub relation: &'static str,
    pub span: &'static str,
    /// Whether the first reading gives the alternative's label elsewhere in the alternative's span.
    pub neighbour: bool,
    /// Whether offer filter 6 counts the alternative as held across a change that the first reading hears.
    pub held_across_arrival: bool,
    pub fit: Fit,
    pub first_fit: Fit,
}

/// How a chord accounts for the notes sounding at a slice.
#[derive(Debug, Serialize)]
pub struct Fit {
    /// The template fit of the surface split over the slice's pitch classes.
    pub template: f64,
    /// Chord members that do not sound.
    pub missing: u32,
    /// Whether the chord's third does not sound.
    pub third_missing: bool,
    /// Pitch classes sounding outside the chord.
    pub outside: u32,
    /// The chord layer's weighted slice rules at the slice, and the slice's duration in quarter notes.
    pub engine: f32,
    pub duration: f64,
    /// The chord members, one bit each from the root, that the engine's segment has not heard
    /// by the time the readings are offered.
    pub unheard: u8,
}

pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<OfferRecord> {
    pieces.par_iter().flat_map_iter(|piece| probe_piece(piece, rules, config)).collect()
}

fn probe_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> Vec<OfferRecord> {
    super::oracle::install(piece);
    let analysis = analyze(&piece.slices, rules, &config.engine);
    let slices = &piece.slices;
    let holders: Vec<Vec<(KeyHypothesisId, Label)>> =
        (0..slices.len()).map(|at| holders_at(&analysis, slices, at, config)).collect();
    let count = piece.analyses[0].1.len();
    let labels: Vec<Vec<Label>> = holders.iter().map(|h| h.iter().map(|(_, l)| *l).collect()).collect();
    let offered = slice_values_by_frame(slices, count, &labels);
    let frame_slices = super::frames::frame_slices(slices, count);
    let experts = PieceExperts::new(piece, config);
    let kinds = experts.offered_kinds(&offered);
    let mut tally: BTreeMap<(usize, usize, Kind, Kind), u64> = BTreeMap::new();
    for frame in (0..count).filter(|&frame| experts.is_labelled(frame)) {
        for rank in 1..kinds[frame].len() {
            *tally.entry((frame_slices[frame], rank, kinds[frame][rank], kinds[frame][0])).or_default() += 1;
        }
    }
    let place = Place { analysis: &analysis, piece, rules, config };
    tally.into_iter().map(|(key, frames)| place.record(&holders[key.0], key, frames)).collect()
}

fn holders_at(
    analysis: &Analysis,
    slices: &[Slice],
    at: usize,
    config: &EvalConfig,
) -> Vec<(KeyHypothesisId, Label)> {
    let heard = Heard::at(analysis, slices, at, config.offer_lag);
    let Some(pool) = OfferPool::heard(&heard) else {
        return vec![];
    };
    offered_holders(&heard, &pool, config)
}

struct Place<'a> {
    analysis: &'a Analysis,
    piece: &'a BenchPiece,
    rules: &'a RuleSet,
    config: &'a EvalConfig,
}

impl Place<'_> {
    fn record(
        &self,
        holders: &[(KeyHypothesisId, Label)],
        (at, rank, kind, first_kind): (usize, usize, Kind, Kind),
        frames: u64,
    ) -> OfferRecord {
        let analysis = self.analysis;
        let ((first, first_label), (holder, label)) = (holders[0], holders[rank]);
        let lagged = lagged_slice(&self.piece.slices, at, self.config.offer_lag);
        let heard = Heard::through(analysis, &self.piece.slices, at, lagged);
        let best = OfferPool::heard(&heard).map_or(0.0, |pool| pool.best);
        let (spans, (differs_in, relation)) = (
            [span_at(analysis, holder, at), span_at(analysis, first, at)],
            label_relation(&label, &first_label),
        );
        let time = self.piece.slices[at].start;
        let measures = &self.piece.measures;
        OfferRecord {
            piece: self.piece.id.clone(),
            measure: measures.get(measure_at(measures, time)).map_or("?".into(), |m| m.number.clone()),
            time,
            rank,
            frames,
            kind,
            category: kind.category().name(),
            first_category: first_kind.category().name(),
            source: source_of(analysis, holder),
            first_source: source_of(analysis, first),
            gap: best - analysis.layers.score(holder),
            label: name(&label),
            first: name(&first_label),
            differs_in,
            relation,
            span: span_relation(spans[0], spans[1]),
            neighbour: is_neighbour(analysis, first, &label, spans[0]),
            held_across_arrival: is_held_across_arrival(
                &heard,
                &Candidate { hypothesis: holder, label: &label, at },
                first,
            ),
            fit: self.fit(holder, &label, at),
            first_fit: self.fit(first, &first_label, at),
        }
    }

    fn fit(&self, holder: KeyHypothesisId, label: &Label, at: usize) -> Fit {
        let slices = &self.piece.slices;
        let segment = segment_at(self.analysis, holder, at).map(|s| s.heard);
        let is_opening = segment.is_some_and(|s| s.start as usize == at);
        let members = label.chord().members().count();
        let heard = segment.map_or(0, |s| s.members_heard);
        let sounding = slices[at].notes.iter().fold(0u16, |mask, n| mask | 1 << pitch_class(n.tpc));
        let chord = chord_set(label);
        let weights: [f64; 12] = std::array::from_fn(|pc| (sounding >> pc & 1) as f64);
        let third = label.chord().members().nth(1).map_or(0, |tpc| 1u16 << pitch_class(tpc));
        let context = ChordSliceContext::at(slices, at, label.chord(), is_opening);
        Fit {
            template: fit(chord, &weights),
            missing: (chord & !sounding).count_ones(),
            third_missing: sounding & third == 0,
            outside: (sounding & !chord).count_ones(),
            engine: self.rules.chord.score_slice(&context),
            duration: slices[at].duration,
            unheard: !heard & ((1u8 << members) - 1),
        }
    }
}

/// Writes a label as its figure in its key, such as "V65/V in g".
fn name(label: &Label) -> String {
    format!("{} in {}", label.figure(), label.key.name())
}
