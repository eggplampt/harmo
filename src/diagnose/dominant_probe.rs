//! Lists the analyst's dominant and leading-tone chords where the analysts agree,
//! with what the reading ranked first at the end holds over them and whether the dominant's root sounds there.

use super::piece_context::PieceContext;
use crate::bench::equivalence_detail::JudgedReading;
use crate::bench::frames::{FRAME, label_runs};
use crate::bench::metrics::is_exact_match;
use crate::bench::runner::{BenchPiece, EvalConfig};
use crate::engine::ruleset::RuleSet;
use crate::pitch::Tpc;
use crate::theory::chord::Quality;
use crate::theory::label::Label;
use rayon::prelude::*;
use serde::Serialize;
use std::collections::BTreeMap;

/// How far before and after a chord the dominant's root is looked for, in quarter notes.
const NEIGHBOURHOOD: f64 = 2.0;

/// One analyst label of the dominant family and what the reading ranked first at the end holds over it.
#[derive(Clone, Debug, Serialize)]
pub struct DominantRecord {
    pub piece: String,
    pub sets: Vec<String>,
    pub measure: String,
    pub expert: String,
    /// The expert's chord as a family member: V, V7, viio, viio7 or viiø7.
    pub family: &'static str,
    pub inversion: u8,
    /// Frames where the analysts agree.
    pub frames: usize,
    pub right: usize,
    pub credited: usize,
    /// Frames of the first-ranked reading's labels, by family member when it names the same dominant.
    pub engine: BTreeMap<String, usize>,
    /// Where the dominant's root sounds: "span", "before", "after", "around" or "absent".
    pub root: &'static str,
    /// The share of the span's duration in which the dominant's root sounds.
    pub root_share: f64,
    /// The share of the span in which the dominant's root is the lowest note.
    pub root_bass_share: f64,
    /// Whether the root sounds in the span's first slice, and whether it is attacked there.
    pub root_at_onset: bool,
    pub root_struck_at_onset: bool,
    /// The share of the span in which the leading tone sounds.
    pub leading_share: f64,
    /// Frames where the second analyst names the same dominant on the other side (V against vii),
    /// then of those, the frames where the reading ranked first at the end has the main analyst's label and the second's.
    pub rival: [usize; 3],
    /// The share of the span in which the minor ninth above the root sounds.
    pub ninth_share: f64,
    /// The chord member of the dominant seventh (1, 3, 5, 7 or 9) lowest at the onset, or "-".
    pub onset_bass: String,
    pub length: f64,
    /// The analyst's next label, as key:figure.
    pub next: String,
    /// The analyst's label before, as key:figure.
    pub prev: String,
}

pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<DominantRecord> {
    pieces.par_iter().flat_map_iter(|piece| probe_piece(piece, rules, config)).collect()
}

/// Returns the family member a label names and the root of its dominant, if it is one.
pub fn family_of(label: &Label) -> Option<(&'static str, Tpc)> {
    let tonic = label.reference_key().tonic;
    let member = match label.quality {
        Quality::Major if label.root == tonic + 1 => "V",
        Quality::DominantSeventh if label.root == tonic + 1 => "V7",
        Quality::Diminished if label.root == tonic + 5 => "viio",
        Quality::DiminishedSeventh if label.root == tonic + 5 => "viio7",
        Quality::HalfDiminishedSeventh if label.root == tonic + 5 => "viiø7",
        _ => return None,
    };
    Some((member, tonic + 1))
}

fn probe_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> Vec<DominantRecord> {
    let context = PieceContext::new(piece, rules, config);
    let main = context.main_frames();
    let view = piece.expert_view(0, context.judging);
    let reading = JudgedReading::new(&context.top);
    let mut records = Vec::new();
    let runs = label_runs(main);
    for (index, &(start, end)) in runs.iter().enumerate() {
        let Some(expert) = main[start] else { continue };
        let Some((family, dominant)) = family_of(&expert) else { continue };
        let agreed: Vec<usize> = (start..end).filter(|&f| !context.is_disagreement(f)).collect();
        let rival = rival_frames(&context, (start, end), (family, dominant));
        if agreed.is_empty() && rival == [0, 0, 0] {
            continue;
        }
        let mut engine = BTreeMap::new();
        let (mut right, mut credited) = (0, 0);
        for &frame in &agreed {
            let top = context.top[frame];
            right += top.is_some_and(|t| is_exact_match(&t, &expert)) as usize;
            credited += view.credit_in(&reading, frame).is_some() as usize;
            *engine.entry(engine_name(top.as_ref(), dominant)).or_default() += 1;
        }
        let (root, root_share) = root_presence(piece, (start, end), dominant);
        let onset = &piece.slices[context.frame_slices[start]];
        let span_share =
            |test: &dyn Fn(&crate::score::slicing::Slice) -> bool| share_where(piece, (start, end), test);
        let root_bass_share = span_share(&|s| s.bass().is_some_and(|b| b.tpc == dominant));
        let leading_share = span_share(&|s| s.notes.iter().any(|n| n.tpc == dominant + 4));
        let next = runs.get(index + 1).and_then(|&(s, _)| main[s]);
        let prev = index.checked_sub(1).and_then(|i| main[runs[i].0]);
        records.push(DominantRecord {
            piece: piece.id.clone(),
            sets: piece.sets.clone(),
            measure: context.measure_of(start),
            expert: format!("{}:{}", expert.key.name(), expert.figure()),
            family,
            inversion: expert.inversion,
            frames: agreed.len(),
            right,
            credited,
            engine,
            root,
            root_share,
            root_bass_share,
            leading_share,
            rival,
            ninth_share: span_share(&|s| s.notes.iter().any(|n| n.tpc == dominant - 5)),
            root_at_onset: onset.notes.iter().any(|n| n.tpc == dominant),
            root_struck_at_onset: onset.notes.iter().any(|n| n.tpc == dominant && n.attacked),
            onset_bass: onset.bass().map_or("-".into(), |b| member_name(b.tpc, dominant)),
            length: (end - start) as f64 * FRAME,
            next: next.map_or("-".into(), |l| format!("{}:{}", l.key.name(), l.figure())),
            prev: prev.map_or("-".into(), |l| format!("{}:{}", l.key.name(), l.figure())),
        });
    }
    records
}

fn engine_name(top: Option<&Label>, dominant: Tpc) -> String {
    match top.and_then(|t| family_of(t).map(|f| (t, f))) {
        Some((label, (member, root))) if root == dominant => format!("{member} {}", label.inversion),
        Some(_) => "other dominant".into(),
        None => top.map_or("-".into(), |t| t.figure()),
    }
}

/// Names a pitch as a member of the dominant ninth chord on `dominant`, or "other".
fn member_name(tpc: Tpc, dominant: Tpc) -> String {
    match tpc - dominant {
        0 => "1",
        4 => "3",
        1 => "5",
        -2 => "7",
        -5 => "b9",
        2 => "9",
        _ => "other",
    }
    .into()
}

/// Where the dominant's root sounds relative to the frames `(start, end)`, and its share of the span.
fn root_presence(piece: &BenchPiece, (start, end): (usize, usize), dominant: Tpc) -> (&'static str, f64) {
    let (from, to) = (start as f64 * FRAME, end as f64 * FRAME);
    let sounds_between = |a: f64, b: f64| {
        let overlapping =
            piece.slices.iter().filter(|s| s.start < b - 1e-6 && s.start + s.duration > a + 1e-6);
        overlapping
            .filter(|s| s.notes.iter().any(|n| n.tpc == dominant))
            .map(|s| (s.start + s.duration).min(b) - s.start.max(a))
            .sum::<f64>()
    };
    let inside = sounds_between(from, to);
    let share = inside / (to - from).max(1e-9);
    let before = sounds_between(from - NEIGHBOURHOOD, from) > 0.0;
    let after = sounds_between(to, to + NEIGHBOURHOOD) > 0.0;
    let place = match (inside > 0.0, before, after) {
        (true, _, _) => "span",
        (false, true, true) => "around",
        (false, true, false) => "before",
        (false, false, true) => "after",
        _ => "absent",
    };
    (place, share)
}

fn share_where(
    piece: &BenchPiece,
    (start, end): (usize, usize),
    test: &dyn Fn(&crate::score::slicing::Slice) -> bool,
) -> f64 {
    let (from, to) = (start as f64 * FRAME, end as f64 * FRAME);
    let overlapping =
        piece.slices.iter().filter(|s| s.start < to - 1e-6 && s.start + s.duration > from + 1e-6);
    let inside: f64 =
        overlapping.filter(|s| test(s)).map(|s| (s.start + s.duration).min(to) - s.start.max(from)).sum();
    inside / (to - from).max(1e-9)
}

/// One segment of the reading ranked first that names the analyst's dominant on the other side (V against vii),
/// rescored with the analyst's chord in its place.
#[derive(Clone, Debug, Serialize)]
pub struct SubstitutionRecord {
    pub piece: String,
    pub sets: Vec<String>,
    pub measure: String,
    pub engine: String,
    pub expert: String,
    pub frames: usize,
    pub length: f64,
    /// Where the dominant's root sounds in the segment, as in `DominantRecord`.
    pub root: &'static str,
    pub root_share: f64,
    /// The analyst's chord's path score less the first-ranked reading's, or `None` if no function allows it.
    pub delta: Option<f32>,
    pub shares: BTreeMap<&'static str, f32>,
}

pub fn probe_substitutions(
    pieces: &[BenchPiece],
    rules: &RuleSet,
    config: &EvalConfig,
) -> Vec<SubstitutionRecord> {
    pieces.par_iter().flat_map_iter(|piece| substitute_piece(piece, rules, config)).collect()
}

fn is_dominant_side(member: &str) -> bool {
    member.starts_with('V')
}

fn substitute_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> Vec<SubstitutionRecord> {
    use super::splice::{SpliceSite, best_splice};
    use crate::engine::path_score::path_of;
    let context = PieceContext::new(piece, rules, config);
    let Some(&(best, _)) = context.analysis.settled.first() else { return vec![] };
    let top = path_of(&context.analysis, &piece.slices, best);
    let main = context.main_frames();
    let mut records = Vec::new();
    for segment in &top {
        let frames: Vec<usize> = (0..main.len())
            .filter(|&f| (segment.slices.0..segment.slices.1).contains(&context.frame_slices[f]))
            .collect();
        let crossing = |f: &usize| {
            let (Some(expert), Some(engine)) = (main[*f], context.top[*f]) else { return false };
            let (Some((a, root_a)), Some((b, root_b))) = (family_of(&expert), family_of(&engine)) else {
                return false;
            };
            root_a == root_b && is_dominant_side(a) != is_dominant_side(b) && !context.is_disagreement(*f)
        };
        let crossed: Vec<usize> = frames.iter().copied().filter(crossing).collect();
        if crossed.is_empty() || crossed.len() * 2 <= frames.len() {
            continue;
        }
        let first = crossed[0];
        let (expert, engine) = (main[first].unwrap(), context.top[first].unwrap());
        let site = SpliceSite {
            slices: &piece.slices,
            top: &top,
            span: segment.slices,
            chord: expert.chord(),
            truncated: None,
        };
        let splice = best_splice(&site, rules);
        let dominant = family_of(&expert).unwrap().1;
        let span = (frames[0], frames[frames.len() - 1] + 1);
        let (root, root_share) = root_presence(piece, span, dominant);
        records.push(SubstitutionRecord {
            piece: piece.id.clone(),
            sets: piece.sets.clone(),
            measure: context.measure_of(first),
            engine: format!("{}:{}", engine.key.name(), engine.figure()),
            expert: format!("{}:{}", expert.key.name(), expert.figure()),
            frames: crossed.len(),
            length: (span.1 - span.0) as f64 * FRAME,
            root,
            root_share,
            delta: splice.as_ref().map(|s| s.delta),
            shares: splice.map(|s| s.shares).unwrap_or_default(),
        });
    }
    records
}

/// Counts the frames where the second analyst names the same dominant on the other side,
/// and those where the reading ranked first at the end has the main analyst's label or the second's.
fn rival_frames(
    context: &PieceContext,
    (start, end): (usize, usize),
    (family, dominant): (&str, Tpc),
) -> [usize; 3] {
    let Some((_, second)) = context.piece.analyses.get(1) else { return [0, 0, 0] };
    let mut counts = [0, 0, 0];
    for frame in start..end {
        let Some(other) = second[frame] else { continue };
        let Some((member, root)) = family_of(&other) else { continue };
        if root != dominant || is_dominant_side(member) == is_dominant_side(family) {
            continue;
        }
        let top = context.top[frame];
        counts[0] += 1;
        counts[1] += top.is_some_and(|t| context.main_frames()[frame].is_some_and(|m| is_exact_match(&t, &m)))
            as usize;
        counts[2] += top.is_some_and(|t| is_exact_match(&t, &other)) as usize;
    }
    counts
}
