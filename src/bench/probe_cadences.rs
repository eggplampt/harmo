//! A probe of the cadence detector's errors: for each labeled cadence or phrase ending, what the reading ranked first at the end
//! detects near it and, where it detects nothing, which rule rejected a cadence there; and for each detected
//! cadence that matches no label, the chords it read and the analyst's labels around it.

use super::cadence_match::{CADENCE_TOLERANCE, match_pairs};
use super::frames::FRAME;
use super::runner::{BenchPiece, EvalConfig, lagged_slice};
use crate::cadence::detector::{Moment, judge};
use crate::cadence::judgment::Judgment;
use crate::cadence::reader::{Arrival, arrivals_in, judgments_top};
use crate::cadence::trace::describe;
use crate::engine::model::KeySegment;
use crate::engine::path::settled_segments;
use crate::engine::ruleset::RuleSet;
use crate::engine::search::{Analysis, analyze};
use rayon::prelude::*;
use serde::Serialize;

/// One labeled cadence, or one detection that matches no label.
#[derive(Serialize)]
pub struct CadenceSite {
    pub piece: String,
    /// `label` for a labeled cadence or phrase ending, `false` for a detection that matches no label.
    pub site: &'static str,
    pub measure: usize,
    pub time: f64,
    pub metric_level: u8,
    pub label: Option<String>,
    pub label_key: Option<String>,
    pub detected: Option<String>,
    pub detected_key: Option<String>,
    /// The nearest detection to a label, or the nearest label to a false detection: its distance and type.
    pub nearest: Option<(f64, String)>,
    /// For a false detection, the distance to the nearest phrase ending the analyst marks.
    pub phrase_end_distance: Option<f64>,
    /// The engine's chords: for a label, the segment at the label and the two before it; for a detection,
    /// the chords it read.
    pub chords: Vec<String>,
    /// The analyst's labels at the site and the two distinct labels before it.
    pub expert: Vec<String>,
    /// For a label that nothing matches, what the detector found on the first-ranked reading's segment that begins
    /// nearest the label, within the tolerance: the rule that rejected it and what it found.
    pub rejected: Option<(String, String)>,
    /// For a site with a detection, the melody at its arrival: the time from the melody note sounding there
    /// to the next onset, the note's duration, and the mean time between onsets before it.
    pub melody: Option<(f64, f64, f64)>,
}

/// Returns the sites of every piece with labels.
pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<CadenceSite> {
    pieces
        .par_iter()
        .filter(|p| p.cadence_labels.is_some())
        .flat_map(|p| piece_sites(p, rules, config))
        .collect()
}

fn piece_sites(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> Vec<CadenceSite> {
    let analysis = analyze(&piece.slices, rules, &config.engine);
    let labels = &piece.cadence_labels.as_ref().unwrap().labels;
    let judgments = judgments_top(&analysis, &piece.slices, config.offer_lag);
    let times: Vec<f64> = judgments.iter().map(|j| piece.slices[j.cadence().slice].start).collect();
    let pairs = match_pairs(labels, &times);
    let segments = top_segments(&analysis, piece);
    let endings = arrivals_in(&segments, &piece.slices, config.offer_lag);
    let mut sites = Vec::new();
    for (index, label) in labels.iter().enumerate() {
        let matched = pairs.iter().find(|(l, _)| *l == index).map(|&(_, d)| &judgments[d]);
        let nearest = nearest(label.time, &times)
            .map(|d| (times[d] - label.time, judgments[d].kind.abbreviation().into()));
        let rejected =
            matched.is_none().then(|| rejection(piece, (&segments, &endings), label.time, config)).flatten();
        sites.push(CadenceSite {
            site: "label",
            label: Some(label.kind.map_or("phrase end", |k| k.abbreviation()).into()),
            label_key: label.key.map(|k| k.name()),
            detected: matched.map(|j| j.kind.abbreviation().into()),
            detected_key: matched.map(|j| j.key.name()),
            nearest,
            phrase_end_distance: None,
            chords: segments_before(piece, &segments, label.time).iter().map(describe).collect(),
            rejected,
            ..site_at(piece, label.time)
        });
    }
    let label_times: Vec<f64> = labels.iter().map(|l| l.time).collect();
    for (index, judgment) in judgments.iter().enumerate() {
        if pairs.iter().any(|(_, d)| *d == index) {
            continue;
        }
        let time = times[index];
        let nearest_label = nearest(time, &label_times).map(|l| {
            (labels[l].time - time, labels[l].kind.map_or("phrase end", |k| k.abbreviation()).into())
        });
        sites.push(CadenceSite {
            site: "false",
            label: None,
            label_key: None,
            detected: Some(judgment.kind.abbreviation().into()),
            detected_key: Some(judgment.key.name()),
            nearest: nearest_label,
            phrase_end_distance: piece
                .phrase_ends
                .as_ref()
                .and_then(|ends| nearest(time, ends).map(|e| ends[e] - time)),
            chords: read_chords(judgment),
            rejected: None,
            ..site_at(piece, time)
        });
    }
    sites
}

fn site_at(piece: &BenchPiece, time: f64) -> CadenceSite {
    let slice = piece.slices.partition_point(|s| s.start <= time + 1e-6).saturating_sub(1);
    CadenceSite {
        piece: piece.id.clone(),
        site: "",
        measure: piece.slices[slice].measure,
        time,
        metric_level: piece.slices[slice].metric_level,
        label: None,
        label_key: None,
        detected: None,
        detected_key: None,
        nearest: None,
        phrase_end_distance: None,
        chords: vec![],
        expert: expert_labels(piece, time),
        rejected: None,
        melody: melody_at(piece, time),
    }
}

fn melody_at(piece: &BenchPiece, time: f64) -> Option<(f64, f64, f64)> {
    let melody = &piece.melody;
    let index = melody.partition_point(|n| n.onset <= time + 0.25).checked_sub(1)?;
    let note = melody[index];
    let next = melody.get(index + 1).map_or(note.onset + note.duration, |n| n.onset);
    let mean = if index == 0 { 1.0 } else { (note.onset - melody[0].onset) / index as f64 };
    Some((next - note.onset, note.duration, mean))
}

fn top_segments(analysis: &Analysis, piece: &BenchPiece) -> Vec<KeySegment> {
    settled_segments(analysis, &piece.slices).iter().map(|s| analysis.layers.segment(s.hypothesis)).collect()
}

fn nearest(time: f64, times: &[f64]) -> Option<usize> {
    (0..times.len()).min_by(|&a, &b| (times[a] - time).abs().total_cmp(&(times[b] - time).abs()))
}

/// The segment sounding at `time` and the two before it, earliest first.
fn segments_before(piece: &BenchPiece, segments: &[KeySegment], time: f64) -> Vec<KeySegment> {
    let at = segments.partition_point(|s| piece.slices[s.heard.start as usize].start <= time + 1e-6);
    segments[at.saturating_sub(3)..at].to_vec()
}

fn read_chords(judgment: &Judgment) -> Vec<String> {
    judgment.chords.iter().map(|c| format!("{:?}: {}", c.role, describe(&c.segment))).collect()
}

/// The analyst's label at `time` and the two distinct labels before it, earliest first.
fn expert_labels(piece: &BenchPiece, time: f64) -> Vec<String> {
    let frames = &piece.analyses[0].1;
    let at = ((time / FRAME).round() as usize).min(frames.len().saturating_sub(1));
    let mut found: Vec<String> = Vec::new();
    for frame in (0..=at).rev() {
        let Some(label) = frames[frame] else { continue };
        let text = format!("{} {}", label.key.name(), label.figure());
        if found.last() != Some(&text) {
            found.push(text);
        }
        if found.len() == 3 {
            break;
        }
    }
    found.reverse();
    found
}

/// What the detector finds on the first-ranked reading's segment that begins nearest `time`, within the tolerance.
fn rejection(
    piece: &BenchPiece,
    (segments, endings): (&[KeySegment], &[Arrival]),
    time: f64,
    config: &EvalConfig,
) -> Option<(String, String)> {
    let start = |s: &KeySegment| piece.slices[s.heard.start as usize].start;
    let index = (0..segments.len())
        .filter(|&i| (start(&segments[i]) - time).abs() <= CADENCE_TOLERANCE + 1e-6)
        .min_by(|&a, &b| (start(&segments[a]) - time).abs().total_cmp(&(start(&segments[b]) - time).abs()));
    let Some(index) = index else {
        return Some((
            "none".into(),
            "no segment of the reading ranked first begins within the tolerance".into(),
        ));
    };
    let horizon = lagged_slice(&piece.slices, segments[index].heard.start as usize, config.offer_lag);
    let heard = segments.partition_point(|s| s.heard.start as usize <= horizon);
    let moment = Moment {
        segments: &segments[..heard],
        index,
        slices: &piece.slices,
        heard_until: f64::INFINITY,
        endings,
    };
    match judge(&moment) {
        Ok(judgment) => Some((
            "cadence.goal_of_passage".into(),
            format!(
                "a {} in {} that the goal rule or a rival match left out",
                judgment.kind.abbreviation(),
                judgment.key.name()
            ),
        )),
        Err(finding) => Some((finding.rule.into(), finding.found)),
    }
}
