//! The cadential six-fours of the main analysis and of the reading ranked first at the end, and how the other reads them.
//!
//! A cadential six-four is a tonic six-four over the dominant that moves to the dominant over the same bass
//! (Kostka, Payne and Almén 2023, pp. 137–138). Analysts write it either as I64 followed by V,
//! or as V with the six-four as suspensions over it (Caplin 2024; DCML's "V(64)").

use super::probe_syntax::corpus_of;
use super::runner::BenchPiece;
use crate::pitch::pitch_class;
use crate::score::slicing::measure_at;
use crate::theory::chord::Quality;
use crate::theory::key::{Degree, Key, Mode};
use crate::theory::label::Label;
use serde::Serialize;
use std::collections::BTreeMap;

/// One cadential six-four, and how the other side reads its frames.
#[derive(Serialize)]
pub struct SixFourEvent {
    pub piece: String,
    pub corpus: String,
    pub measure: String,
    /// Whose six-four it is: the analyst's or the engine's.
    pub side: &'static str,
    /// How that side writes it: "I64" or "V".
    pub written: &'static str,
    pub frames: usize,
    /// The other side's reading of its frames, by kind, in frames.
    pub other_reads: BTreeMap<&'static str, usize>,
    /// The other side's figures over its frames, in frames.
    pub other_figures: BTreeMap<String, usize>,
    /// Whether the other side's label at the six-four's first frame continues from the frame before.
    pub other_continues: bool,
    /// The metric level of the slice sounding at the six-four's first frame.
    pub onset_level: u8,
    /// Whether the dominant is the lowest note at the six-four's first frame.
    pub dominant_lowest: bool,
    /// Whether the dominant stays the lowest note through the six-four and into the frame after it.
    pub dominant_held: bool,
}

pub fn six_four_events(piece: &BenchPiece, top: &[Option<Label>]) -> Vec<SixFourEvent> {
    let expert = &piece.analyses[0].1;
    let mut events = Vec::new();
    for (span, label, written) in spans(expert, Some(piece)) {
        events.push(event(piece, "analyst", written, span, label, top));
    }
    for (span, label, written) in spans(top, Some(piece)) {
        events.push(event(piece, "engine", written, span, label, expert));
    }
    events
}

/// The frames of each cadential six-four in a reading. With the piece's sounds, a root-position V
/// whose onset sounds a six-four over the dominant counts too, for as long as that six-four sounds.
fn spans(labels: &[Option<Label>], piece: Option<&BenchPiece>) -> Vec<((usize, usize), Label, &'static str)> {
    let chords = label_runs(labels);
    let mut found = Vec::new();
    for (i, &(start, end, label)) in chords.iter().enumerate() {
        let next = chords.get(i + 1).filter(|n| n.0 == end).map(|n| n.2);
        if is_tonic_six_four(&label) && next.is_some_and(|n| is_root_v_of(&n, label.reference_key())) {
            found.push(((start, end), label, "I64"));
        } else if let Some(piece) = piece.filter(|_| is_root_v_of(&label, label.reference_key())) {
            let sounding = (start..end).take_while(|&f| sounds_six_four(piece, f, label.reference_key()));
            let last = sounding.last();
            if let Some(last) = last {
                found.push(((start, last + 1), label, "V"));
            }
        }
    }
    found
}

fn event(
    piece: &BenchPiece,
    side: &'static str,
    written: &'static str,
    (start, end): (usize, usize),
    label: Label,
    other: &[Option<Label>],
) -> SixFourEvent {
    let (mut other_reads, mut other_figures) = (BTreeMap::new(), BTreeMap::new());
    for frame in start..end {
        let reading = other.get(frame).copied().flatten();
        *other_reads.entry(reading_kind(&label, reading)).or_insert(0) += 1;
        *other_figures.entry(reading.map_or("-".into(), |l| l.figure())).or_insert(0) += 1;
    }
    let time = start as f64 * super::frames::FRAME + 1e-6;
    let measure = measure_at(&piece.measures, time);
    let onset = piece.slices.iter().take_while(|s| s.start <= time).last();
    let dominant = pitch_class(label.reference_key().tpc_of(Degree { number: 5, alteration: 0 }));
    SixFourEvent {
        piece: piece.id.clone(),
        corpus: corpus_of(piece),
        measure: piece.measures.get(measure).map_or("?".into(), |m| m.number.clone()),
        side,
        written,
        frames: end - start,
        other_reads,
        other_figures,
        other_continues: start > 0 && other.get(start - 1) == other.get(start),
        onset_level: onset.map_or(0, |s| s.metric_level),
        dominant_lowest: piece.sounds.lowest.get(start) == Some(&Some(dominant)),
        dominant_held: (start..=end).all(|f| piece.sounds.lowest.get(f) == Some(&Some(dominant))),
    }
}

/// How another reading reads a frame of a six-four written as `own`.
fn reading_kind(own: &Label, other: Option<Label>) -> &'static str {
    let Some(other) = other else { return "unlabeled" };
    let key = own.reference_key();
    if other == *own {
        "same"
    } else if other.reference_key() != key {
        if other.root == own.root && other.inversion == own.inversion {
            "same chord, other key"
        } else {
            "other key"
        }
    } else if is_tonic_six_four(&other) {
        "I64"
    } else if is_root_v_of(&other, key) {
        "V"
    } else {
        "other chord"
    }
}

/// Runs of frames with one label: (start, end, label).
fn label_runs(labels: &[Option<Label>]) -> Vec<(usize, usize, Label)> {
    let mut runs: Vec<(usize, usize, Label)> = Vec::new();
    for (frame, label) in labels.iter().enumerate() {
        let Some(label) = *label else { continue };
        match runs.last_mut() {
            Some(run) if run.2 == label && run.1 == frame => run.1 = frame + 1,
            _ => runs.push((frame, frame + 1, label)),
        }
    }
    runs
}

fn is_tonic_six_four(label: &Label) -> bool {
    let is_triad = matches!(label.quality, Quality::Major | Quality::Minor);
    label.degree == Degree { number: 1, alteration: 0 } && label.inversion == 2 && is_triad
}

fn is_root_v_of(label: &Label, key: Key) -> bool {
    let is_v = matches!(label.quality, Quality::Major | Quality::DominantSeventh);
    label.reference_key() == key
        && label.degree.number == 5
        && label.degree.alteration == 0
        && is_v
        && label.inversion == 0
}

/// Whether the dominant of `key` is the lowest note and its tonic and mediant sound without its leading tone.
fn sounds_six_four(piece: &BenchPiece, frame: usize, key: Key) -> bool {
    let pc = |number: u8, alteration: i8| pitch_class(key.tpc_of(Degree { number, alteration }));
    let sounding = piece.sounds.sounding.get(frame).copied().unwrap_or(0);
    let has = |pc: u8| sounding & (1 << pc) != 0;
    let leading = pc(7, if key.mode == Mode::Minor { 1 } else { 0 });
    piece.sounds.lowest.get(frame).copied().flatten() == Some(pc(5, 0))
        && has(pc(1, 0))
        && has(pc(3, 0))
        && !has(leading)
}
