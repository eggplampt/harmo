//! Classifies each span of an analysis's labels by whether the notes sounding under it spell its chord.

use super::frames::{FRAME, label_runs};
use super::surface_fit::{PcSet, PcWeights, SurfaceClass, classify};
use crate::pitch::{Tpc, pitch_class};
use crate::score::slicing::Slice;
use crate::theory::label::Label;

/// Overlaps shorter than this, in quarter notes, come from rounding at the frame grid and are left out.
const OVERLAP_EPSILON: f64 = 1e-6;

/// Returns the class of each frame: that of the span of equal labels it lies in,
/// or `None` where the frame has no label.
pub fn surface_classes(slices: &[Slice], labels: &[Option<Label>]) -> Vec<Option<SurfaceClass>> {
    let mut classes = vec![None; labels.len()];
    for (start, end) in label_runs(labels) {
        let Some(label) = &labels[start] else {
            continue;
        };
        let weights = pc_weights(&sounding_notes(slices, frame_times(start, end)));
        let class = classify(pitch_class(label.root), chord_set(label), &weights);
        classes[start..end].fill(Some(class));
    }
    classes
}

/// Returns the time span, in quarter notes, of the frames from `start` up to `end`.
pub fn frame_times(start: usize, end: usize) -> (f64, f64) {
    (start as f64 * FRAME, end as f64 * FRAME)
}

/// Returns how long each spelled pitch sounds within the span, in order of first sounding.
/// Each note adds the part of its duration inside the span, so a doubled pitch counts once per note.
pub fn sounding_notes(slices: &[Slice], (start, end): (f64, f64)) -> Vec<(Tpc, f64)> {
    let mut sounding: Vec<(Tpc, f64)> = Vec::new();
    let first = slices.partition_point(|s| s.start + s.duration <= start);
    for slice in slices[first..].iter().take_while(|s| s.start < end) {
        let overlap = (slice.start + slice.duration).min(end) - slice.start.max(start);
        for note in slice.notes.iter().filter(|_| overlap > OVERLAP_EPSILON) {
            match sounding.iter_mut().find(|(tpc, _)| *tpc == note.tpc) {
                Some((_, duration)) => *duration += overlap,
                None => sounding.push((note.tpc, overlap)),
            }
        }
    }
    sounding
}

/// Sums the durations of spelled pitches by pitch class.
pub fn pc_weights(sounding: &[(Tpc, f64)]) -> PcWeights {
    let mut weights = [0.0; 12];
    for &(tpc, duration) in sounding {
        weights[pitch_class(tpc) as usize] += duration;
    }
    weights
}

/// Returns the pitch classes of the chord a label names.
pub fn chord_set(label: &Label) -> PcSet {
    label.chord().members().fold(0, |set, tpc| set | 1 << pitch_class(tpc))
}

/// Probe: classes with retained notes added at a weight, from env RETAIN_PROBE="span,register,weight".
pub fn probe_classes(
    score: &crate::score::model::Score,
    slices: &[Slice],
    labels: &[Option<Label>],
) -> Vec<Option<(SurfaceClass, PcWeights, PcWeights)>> {
    let Ok(spec) = std::env::var("RETAIN_PROBE") else { return vec![] };
    let v: Vec<f64> = spec.split(',').map(|x| x.parse().unwrap()).collect();
    let retention = crate::score::retention::Retention { span: v[0], register: v[1] as i32 };
    let retained = crate::score::retention::retained_notes(score, slices, retention);
    let mut classes = vec![None; labels.len()];
    for (start, end) in label_runs(labels) {
        let Some(label) = &labels[start] else { continue };
        let (t0, t1) = frame_times(start, end);
        let mut weights = pc_weights(&sounding_notes(slices, (t0, t1)));
        let base = weights;
        let first = slices.partition_point(|s| s.start + s.duration <= t0);
        for (slice, kept) in slices[first..].iter().zip(&retained[first..]).take_while(|(s, _)| s.start < t1)
        {
            let overlap = (slice.start + slice.duration).min(t1) - slice.start.max(t0);
            if overlap <= OVERLAP_EPSILON {
                continue;
            }
            for note in kept.iter().filter(|n| {
                (v.len() < 4 || v[3] == 0.0 || n.onset >= t0 - 1e-6) && (v.len() < 5 || n.was_bass)
            }) {
                weights[pitch_class(note.tpc) as usize] += v[2] * overlap;
            }
        }
        classes[start..end].fill(Some((
            classify(pitch_class(label.root), chord_set(label), &weights),
            base,
            weights,
        )));
    }
    classes
}

pub fn probe_report(piece: &super::runner::BenchPiece, top: &[Option<Label>]) {
    if piece.probe_surface.is_empty() {
        return;
    }
    use std::collections::BTreeMap;
    let name = |c: Option<SurfaceClass>| match c {
        Some(SurfaceClass::Clear) => "clear",
        Some(SurfaceClass::Hard(super::surface_fit::HardShape::Thin)) => "thin",
        Some(SurfaceClass::Hard(super::surface_fit::HardShape::Foreign)) => "foreign",
        Some(SurfaceClass::Hard(super::surface_fit::HardShape::Third)) => "third",
        Some(SurfaceClass::Hard(super::surface_fit::HardShape::Other)) => "other",
        Some(SurfaceClass::Silent) => "silent",
        None => "none",
    };
    let mut counts: BTreeMap<(&str, &str, bool, i8), u64> = BTreeMap::new();
    let mut pair: BTreeMap<(&str, bool, bool), u64> = BTreeMap::new();
    let (main, second) = piece.analysis_frames();
    for (frame, label) in main.iter().enumerate() {
        let Some(label) = label else { continue };
        let right = top[frame].as_ref().is_some_and(|t| pitch_class(t.root) == pitch_class(label.root));
        let agree = match second.and_then(|s| s[frame].as_ref()) {
            Some(s) => (pitch_class(s.root) == pitch_class(label.root)) as i8,
            None => -1,
        };
        let (class, base, ret) = piece.probe_surface[frame].unwrap();
        *counts.entry((name(piece.surface[frame]), name(Some(class)), right, agree)).or_default() += 1;
        if let (false, Some(t)) = (right, top[frame].as_ref()) {
            let (e, o) = (chord_set(label), chord_set(t));
            let f = super::surface_fit::fit;
            let wins = |w: &PcWeights| f(e, w) > f(o, w) + 1e-9;
            *pair.entry((name(piece.surface[frame]), wins(&base), wins(&ret))).or_default() += 1;
        }
    }
    let sets = piece.sets.join("+");
    for ((a, b, r), n) in pair {
        eprintln!("PAIR {} {} {a} {b} {r} {n}", piece.id, sets);
    }
    for ((a, b, r, g), n) in counts {
        eprintln!("PROBE {} {} {a} {b} {r} {g} {n}", piece.id, sets);
    }
}
