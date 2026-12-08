use super::*;
use crate::bench::runner::EvalConfig;
use crate::engine::path::best_segments;
use crate::engine::ruleset::{RuleSet, Weights};
use crate::engine::search::analyze;
use crate::rules::default_rules;
use crate::score::musicxml::read_score;
use crate::score::slicing::slice_score;
use std::path::Path;

/// The cadence fixture's slices and analysis.
fn analyze_cadence() -> (Vec<Slice>, Analysis) {
    let score = read_score(Path::new("tests/fixtures/cadence.musicxml")).unwrap();
    let slices = slice_score(&score);
    let rules = RuleSet::new(default_rules(), &Weights::new()).unwrap();
    let analysis = analyze(&slices, &rules, &EvalConfig::default().engine);
    (slices, analysis)
}

/// Rebuilds the reading held at each moment as a consumer of the document does:
/// the segments of the moment before that begin before the first one listed, then those listed.
fn rebuild(moments: &[MomentOutput]) -> Vec<Vec<HeldSegmentOutput>> {
    let mut readings: Vec<Vec<HeldSegmentOutput>> = Vec::new();
    for moment in moments {
        let mut reading = readings.last().cloned().unwrap_or_default();
        if let Some(first) = moment.segments.first() {
            reading.retain(|segment| segment.start < first.start);
        }
        reading.extend(moment.segments.iter().cloned());
        readings.push(reading);
    }
    readings
}

fn held_segments(segments: &[SegmentReading]) -> Vec<HeldSegmentOutput> {
    segments.iter().map(held_segment).collect()
}

#[test]
fn there_is_a_moment_for_every_slice() {
    let (slices, analysis) = analyze_cadence();
    assert_eq!(moments_output(&analysis, &slices).len(), slices.len());
}

#[test]
fn each_moment_rebuilds_the_reading_of_the_best_hypothesis_of_its_beam() {
    let (slices, analysis) = analyze_cadence();
    let expected: Vec<Vec<HeldSegmentOutput>> = (0..slices.len())
        .map(|at| {
            let best = best_hypothesis_after(&analysis, &slices, at).unwrap();
            held_segments(&segments_of(&analysis, &slices, best))
        })
        .collect();
    assert_eq!(rebuild(&moments_output(&analysis, &slices)), expected);
}

#[test]
fn the_last_moment_rebuilds_the_top_reading() {
    let (slices, analysis) = analyze_cadence();
    let readings = rebuild(&moments_output(&analysis, &slices));
    assert_eq!(readings.last().unwrap(), &held_segments(&best_segments(&analysis, &slices)));
}

#[test]
fn a_moment_lists_only_the_segments_that_changed() {
    let (slices, analysis) = analyze_cadence();
    let listed: usize = moments_output(&analysis, &slices).iter().map(|moment| moment.segments.len()).sum();
    let whole: usize = rebuild(&moments_output(&analysis, &slices)).iter().map(Vec::len).sum();
    assert!(listed < whole);
}
