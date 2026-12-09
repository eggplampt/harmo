//! Labeled cadences that the detector hears as a cadence of the other kind in another key:
//! a half cadence as an authentic cadence, or an authentic cadence as a half cadence.

use super::cadence_labels::{CadenceLabel, CadenceSource};
use super::cadence_match::match_pairs;
use super::frames::FRAME;
use super::probe_syntax::corpus_of;
use super::runner::{BenchPiece, EvalConfig, now_frames, top_frames};
use crate::cadence::reader::{cadences_now, cadences_top};
use crate::cadence::{Cadence, CadenceKind};
use crate::engine::search::Analysis;
use crate::theory::key::Key;
use crate::theory::label::Label;
use serde::Serialize;

/// A typed label and what the readings at the moment and the reading ranked first at the end detect there.
#[derive(Serialize)]
pub struct CadenceConfusion {
    pub piece: String,
    pub corpus: String,
    pub time: f64,
    pub label: &'static str,
    pub label_key: String,
    /// The detection matched in the readings held at the moment, as (type, key, fifths from the label's key).
    pub now: Option<(&'static str, String, i32)>,
    pub top: Option<(&'static str, String, i32)>,
    /// The chord read at the label by the reading held at the moment and by the reading ranked first at the end,
    /// as (figure, fifths from the label's key to the key it is read in, degree of its root there).
    pub now_reading: Option<(String, i32, u8)>,
    pub top_reading: Option<(String, i32, u8)>,
}

/// Every typed label of a DCML piece, with its matched detections and the chords read there.
pub fn cadence_confusions(
    piece: &BenchPiece,
    analysis: &Analysis,
    config: &EvalConfig,
) -> Vec<CadenceConfusion> {
    let Some(labels) = piece.cadence_labels.as_ref().filter(|l| l.source == CadenceSource::Dcml) else {
        return vec![];
    };
    let lag = config.offer_lag;
    let count = piece.analyses[0].1.len();
    let (now_labels, top_labels) = (now_frames(analysis, piece, count, config), top_frames(analysis, piece));
    let matched = |detections: Vec<Cadence>| {
        let times: Vec<f64> = detections.iter().map(|d| piece.slices[d.slice].start).collect();
        let pairs = match_pairs(&labels.labels, &times);
        move |label: usize| pairs.iter().find(|p| p.0 == label).map(|p| detections[p.1])
    };
    let now = matched(cadences_now(analysis, &piece.slices, lag));
    let top = matched(cadences_top(analysis, &piece.slices, lag));
    labels
        .labels
        .iter()
        .enumerate()
        .filter_map(|(i, label)| {
            let kind = label.kind?;
            let describe = |d: Cadence| (d.kind.abbreviation(), d.key.name(), fifths(label, d.key));
            let frame = ((label.time / FRAME).round() as usize).min(count.saturating_sub(1));
            let read = |labels: &[Option<Label>]| {
                let reading = labels.get(frame).copied().flatten()?;
                let key = reading.reference_key();
                Some((reading.figure(), fifths(label, key), key.degree_of(reading.root).number))
            };
            Some(CadenceConfusion {
                piece: piece.id.clone(),
                corpus: corpus_of(piece),
                time: label.time,
                label: CadenceKind::abbreviation(kind),
                label_key: label.key.map_or("?".into(), |k| k.name()),
                now: now(i).map(describe),
                top: top(i).map(describe),
                now_reading: read(&now_labels),
                top_reading: read(&top_labels),
            })
        })
        .collect()
}

fn fifths(label: &CadenceLabel, key: Key) -> i32 {
    label.key.map_or(99, |k| key.tonic - k.tonic)
}
