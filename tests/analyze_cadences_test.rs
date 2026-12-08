//! End-to-end tests of the cadences in the analysis document.

use harmo::bench::runner::EvalConfig;
use harmo::cadence::reader::cadences_top;
use harmo::engine::ruleset::{RuleSet, Weights};
use harmo::engine::search::analyze;
use harmo::output::analysis::{AnalysisOutput, build_output};
use harmo::rules::default_rules;
use harmo::score::musicxml::read_score;
use harmo::score::slicing::slice_score;
use serde_json::Value;
use std::path::Path;

/// The cadence fixture's analysis document as JSON, and the slices of the cadences the bench detects.
fn analyze_cadence() -> (Value, Vec<usize>) {
    let score = read_score(Path::new("tests/fixtures/cadence.musicxml")).unwrap();
    let slices = slice_score(&score);
    let rules = RuleSet::new(default_rules(), &Weights::new()).unwrap();
    let config = EvalConfig::default();
    let analysis = analyze(&slices, &rules, &config.engine);
    let output: AnalysisOutput = build_output(&score, &slices, &analysis, &rules, &config);
    let detected = cadences_top(&analysis, &slices, config.offer_lag).iter().map(|c| c.slice).collect();
    (serde_json::to_value(&output).unwrap(), detected)
}

fn first_cadence(document: &Value) -> &Value {
    &document["cadences"]["top"][0]
}

#[test]
fn the_document_lists_the_cadences_the_bench_detects() {
    let (document, detected) = analyze_cadence();
    let slices: Vec<usize> = document["cadences"]["top"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["slice"].as_u64().unwrap() as usize)
        .collect();
    assert_eq!(slices, detected);
}

#[test]
fn the_final_cadence_is_a_pac_in_c_in_measure_four() {
    let (document, _) = analyze_cadence();
    let cadence = first_cadence(&document);
    assert_eq!(
        (&cadence["kind"], &cadence["key"], &cadence["measure"]),
        (&"PAC".into(), &"C".into(), &"4".into())
    );
}

#[test]
fn the_cadence_names_its_chords_by_role() {
    let (document, _) = analyze_cadence();
    let chords: Vec<(&str, &str)> = first_cadence(&document)["chords"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| (c["role"].as_str().unwrap(), c["figure"].as_str().unwrap()))
        .collect();
    assert_eq!(chords, vec![("preceding", "IV"), ("dominant", "V7"), ("arrival", "I")]);
}

#[test]
fn every_rule_in_the_trace_is_in_the_rule_catalog() {
    let (document, _) = analyze_cadence();
    let catalog: Vec<&Value> = document["rules"].as_array().unwrap().iter().map(|r| &r["id"]).collect();
    let traced = first_cadence(&document)["trace"].as_array().unwrap().iter().map(|f| &f["rule"]);
    assert!(traced.clone().count() > 0 && traced.into_iter().all(|rule| catalog.contains(&rule)));
}

#[test]
fn no_cadence_is_offered_as_an_alternative_below_the_cadence() {
    let (document, _) = analyze_cadence();
    let alternative = &first_cadence(&document)["alternatives"][0];
    assert!(alternative["cadence"].is_null() && alternative["score_gap"].as_f64().unwrap() > 0.0);
}

#[test]
fn no_cadence_carries_the_finding_of_the_rule_that_rejected_one() {
    let (document, _) = analyze_cadence();
    let alternative = &first_cadence(&document)["alternatives"][0];
    assert!(alternative["trace"][0]["rule"].as_str().unwrap().starts_with("cadence."));
}
