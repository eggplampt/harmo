//! End-to-end tests that the analysis document offers each span the readings the bench offers.

use harmo::bench::layer_frames::layer_offers_at;
use harmo::bench::layer_offers::ChordName;
use harmo::bench::offer_pool::OfferPool;
use harmo::bench::offer_related_keys::RelatedKeyOffers;
use harmo::bench::runner::{EvalConfig, offered_from};
use harmo::engine::path::settled_segments;
use harmo::engine::ruleset::{RuleSet, Weights};
use harmo::engine::search::{Analysis, analyze};
use harmo::heard::Heard;
use harmo::output::analysis::{AnalysisOutput, SegmentOutput, Status, build_output};
use harmo::output::offers::JointOfferOutput;
use harmo::pitch::tpc_name;
use harmo::rules::default_rules;
use harmo::score::musicxml::read_score;
use harmo::score::slicing::{Slice, slice_score};
use std::path::Path;

/// The cadence fixture analyzed with default settings, with its document.
struct Analyzed {
    slices: Vec<Slice>,
    analysis: Analysis,
    output: AnalysisOutput,
    config: EvalConfig,
}

fn analyze_cadence() -> Analyzed {
    analyze_cadence_with(EvalConfig::default())
}

fn analyze_cadence_with(config: EvalConfig) -> Analyzed {
    let score = read_score(Path::new("tests/fixtures/cadence.musicxml")).unwrap();
    let slices = slice_score(&score);
    let rules = RuleSet::new(default_rules(), &Weights::new()).unwrap();
    let analysis = analyze(&slices, &rules, &config.engine);
    let output = build_output(&score, &slices, &analysis, &rules, &config);
    Analyzed { slices, analysis, output, config }
}

/// The first slice of each span of the hypothesis ranked first at the end.
fn span_starts(analyzed: &Analyzed) -> Vec<usize> {
    settled_segments(&analyzed.analysis, &analyzed.slices).iter().map(|s| s.slices.0).collect()
}

#[test]
fn each_span_offers_the_joint_readings_the_bench_offers_for_its_first_slice() {
    let analyzed = analyze_cadence();
    let bench = |at: usize| -> Vec<(String, String)> {
        let heard = Heard::at(&analyzed.analysis, &analyzed.slices, at, analyzed.config.offer_lag);
        let pool = OfferPool::heard(&heard).unwrap();
        let offered = offered_from(&heard, &pool, &analyzed.config);
        offered.iter().map(|l| (l.key.name(), l.figure())).collect()
    };
    let expected: Vec<_> = span_starts(&analyzed).into_iter().map(bench).collect();
    let shown = |joint: &[JointOfferOutput]| -> Vec<(String, String)> {
        joint.iter().map(|o| (o.reading.key.clone(), o.reading.figure.clone())).collect()
    };
    let actual: Vec<_> = analyzed.output.segments.iter().map(|s| shown(&s.offered.joint)).collect();
    assert!(expected.iter().any(|offers| offers.len() > 1) && actual == expected);
}

#[test]
fn each_span_offers_the_keys_the_bench_offers_by_layer_for_its_first_slice() {
    let analyzed = analyze_cadence();
    let bench = |at: usize| -> Vec<String> {
        let offers = layer_offers_at(&analyzed.analysis, &analyzed.slices, at, &analyzed.config);
        offers.keys.iter().map(|k| k.name()).collect()
    };
    let expected: Vec<_> = span_starts(&analyzed).into_iter().map(bench).collect();
    let shown = |s: &SegmentOutput| -> Vec<String> { s.offered.keys.iter().map(|k| k.key.clone()).collect() };
    let actual: Vec<_> = analyzed.output.segments.iter().map(shown).collect();
    assert!(expected.iter().any(|keys| !keys.is_empty()) && actual == expected);
}

#[test]
fn each_span_offers_the_chords_the_bench_offers_by_layer_for_its_first_slice() {
    let analyzed = analyze_cadence();
    let bench = |at: usize| -> Vec<(String, u8)> {
        let offers = layer_offers_at(&analyzed.analysis, &analyzed.slices, at, &analyzed.config);
        let name = |c: &ChordName| (format!("{}{}", tpc_name(c.root), c.quality.label()), c.inversion);
        offers.chords.iter().map(name).collect()
    };
    let expected: Vec<_> = span_starts(&analyzed).into_iter().map(bench).collect();
    let shown = |s: &SegmentOutput| -> Vec<(String, u8)> {
        s.offered.chords.iter().map(|c| (c.chord.clone(), c.inversion)).collect()
    };
    let actual: Vec<_> = analyzed.output.segments.iter().map(shown).collect();
    assert!(expected.iter().any(|chords| !chords.is_empty()) && actual == expected);
}

#[test]
fn every_offered_reading_key_and_chord_has_a_trace() {
    let analyzed = analyze_cadence();
    let offered = analyzed.output.segments.iter().map(|s| &s.offered);
    let traces: Vec<usize> = offered
        .flat_map(|o| {
            let joint = o.joint.iter().map(|j| j.trace.len());
            let keys = o.keys.iter().map(|k| k.holder.trace.len());
            joint.chain(keys).chain(o.chords.iter().map(|c| c.holder.trace.len())).collect::<Vec<_>>()
        })
        .collect();
    assert!(!traces.is_empty() && traces.iter().all(|&count| count > 0));
}

#[test]
fn a_span_is_interpretive_exactly_when_another_reading_is_offered_within_the_interpretive_margin() {
    let defaults = EvalConfig::default();
    let within_margin = EvalConfig {
        offer_margin: defaults.interpretive_margin,
        related_key_offers: RelatedKeyOffers::Off,
        ..defaults
    };
    let analyzed = analyze_cadence_with(within_margin);
    let agrees = |s: &SegmentOutput| {
        let has_rival = s.offered.joint.iter().any(|o| o.reading != s.reading);
        has_rival == (s.status == Status::Interpretive)
    };
    assert!(analyzed.output.segments.iter().all(agrees));
}

#[test]
fn the_best_offered_key_falls_short_of_the_beam_by_nothing() {
    let analyzed = analyze_cadence();
    let first_shortfalls = analyzed.output.segments.iter().filter_map(|s| s.offered.keys.first());
    assert!(first_shortfalls.map(|k| k.holder.shortfall).all(|shortfall| shortfall == 0.0));
}

#[test]
fn a_chord_offer_names_its_roman_numeral_exactly_when_it_is_a_figure_heard_at_the_beat() {
    let analyzed = analyze_cadence();
    let chords = analyzed.output.segments.iter().flat_map(|span| &span.offered.chords);
    assert!(chords.into_iter().all(|chord| chord.heard_as.is_some() == chord.heard_at_beat));
}

#[test]
fn each_span_offers_once_settled_the_joint_readings_the_bench_judges_for_its_first_slice() {
    let analyzed = analyze_cadence();
    let settled = analyzed.config.settled();
    let bench = |at: usize| -> Vec<(String, String)> {
        let heard = Heard::at(&analyzed.analysis, &analyzed.slices, at, settled.offer_lag);
        let pool = OfferPool::heard(&heard).unwrap();
        let offered = offered_from(&heard, &pool, &settled);
        offered.iter().map(|l| (l.key.name(), l.figure())).collect()
    };
    let expected: Vec<_> = span_starts(&analyzed).into_iter().map(bench).collect();
    let shown = |s: &SegmentOutput| -> Vec<(String, String)> {
        s.settled.joint.iter().map(|o| (o.reading.key.clone(), o.reading.figure.clone())).collect()
    };
    let actual: Vec<_> = analyzed.output.segments.iter().map(shown).collect();
    assert_eq!(actual, expected);
}
