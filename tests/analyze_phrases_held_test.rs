//! End-to-end tests of the held phrase endings in the analysis document.

use harmo::bench::runner::EvalConfig;
use harmo::engine::ruleset::{RuleSet, Weights};
use harmo::engine::search::analyze;
use harmo::output::analysis::build_output;
use harmo::rules::default_rules;
use harmo::score::musicxml::read_score;
use harmo::score::slicing::slice_score;
use serde_json::Value;
use std::path::Path;

/// The cadence fixture's analysis document as JSON.
fn analyze_cadence() -> Value {
    let score = read_score(Path::new("tests/fixtures/cadence.musicxml")).unwrap();
    let slices = slice_score(&score);
    let rules = RuleSet::new(default_rules(), &Weights::new()).unwrap();
    let config = EvalConfig::default();
    let analysis = analyze(&slices, &rules, &config.engine);
    serde_json::to_value(build_output(&score, &slices, &analysis, &rules, &config)).unwrap()
}

fn list<'a>(value: &'a Value, key: &str) -> &'a Vec<Value> {
    value[key].as_array().unwrap()
}

fn index(value: &Value) -> u64 {
    value.as_u64().unwrap()
}

/// The first and last slices of every run of moments of every held ending, flattened in document order.
fn run_bounds(document: &Value) -> Vec<u64> {
    let bounds = |ending: &Value| -> Vec<u64> {
        list(ending, "moments").iter().flat_map(|run| [index(&run[0]), index(&run[1])]).collect()
    };
    list(&document["phrases"], "held").iter().flat_map(bounds).collect()
}

#[test]
fn the_endings_held_after_the_last_slice_are_those_of_the_top_division() {
    let document = analyze_cadence();
    let last = list(&document, "slices").len() as u64 - 1;
    let slice = |ending: &Value| index(&ending["slice"]);
    let is_held_last = |ending: &&Value| index(&list(ending, "moments").last().unwrap()[1]) == last;
    let held: Vec<u64> = list(&document["phrases"], "held").iter().filter(is_held_last).map(slice).collect();
    let top: Vec<u64> = list(&document["phrases"], "top").iter().map(slice).collect();
    assert_eq!(held, top);
}

#[test]
fn held_endings_are_in_time_order() {
    let document = analyze_cadence();
    let slices: Vec<u64> = list(&document["phrases"], "held").iter().map(|e| index(&e["slice"])).collect();
    assert!(slices.is_sorted_by(|a, b| a < b));
}

#[test]
fn the_runs_of_an_ending_are_in_order_and_apart() {
    let document = analyze_cadence();
    let is_ordered = |ending: &Value| {
        let runs = list(ending, "moments");
        runs.iter().all(|run| index(&run[0]) <= index(&run[1]))
            && runs.windows(2).all(|pair| index(&pair[0][1]) + 1 < index(&pair[1][0]))
    };
    assert!(list(&document["phrases"], "held").iter().all(is_ordered));
}

#[test]
fn every_run_lies_within_the_slices() {
    let document = analyze_cadence();
    let count = list(&document, "slices").len() as u64;
    assert!(run_bounds(&document).iter().all(|&bound| bound < count));
}

#[test]
fn no_ending_is_held_before_its_own_slice_has_sounded() {
    let document = analyze_cadence();
    let is_causal = |ending: &Value| index(&list(ending, "moments")[0][0]) >= index(&ending["slice"]);
    assert!(list(&document["phrases"], "held").iter().all(is_causal));
}

#[test]
fn the_fixture_holds_an_ending() {
    let document = analyze_cadence();
    assert!(!list(&document["phrases"], "held").is_empty());
}
