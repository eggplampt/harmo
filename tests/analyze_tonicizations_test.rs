//! End-to-end tests of the tonicizations in the analysis document.
//!
//! The modulation fixture is in C for four measures and in G for four more.
//! In measure 3 its first-ranked reading has V7/V and then V in C, a tonicization of V within C,
//! and from measure 5 a modulation to G, which is confirmed and is not a tonicization.

use harmo::bench::runner::EvalConfig;
use harmo::engine::ruleset::{RuleSet, Weights};
use harmo::engine::search::analyze;
use harmo::output::analysis::build_output;
use harmo::rules::default_rules;
use harmo::score::musicxml::read_score;
use harmo::score::slicing::slice_score;
use serde_json::{Value, json};
use std::path::Path;

/// The analysis document of the modulation fixture as JSON.
fn document() -> Value {
    let score = read_score(Path::new("tests/fixtures/modulation.musicxml")).unwrap();
    let slices = slice_score(&score);
    let rules = RuleSet::new(default_rules(), &Weights::new()).unwrap();
    let config = EvalConfig::default();
    let analysis = analyze(&slices, &rules, &config.engine);
    serde_json::to_value(build_output(&score, &slices, &analysis, &rules, &config)).unwrap()
}

fn top() -> Vec<Value> {
    document()["tonicizations"]["top"].as_array().unwrap().clone()
}

#[test]
fn the_modulation_to_g_is_not_a_tonicization() {
    assert_eq!(top().len(), 1);
}

#[test]
fn an_applied_dominant_and_the_tonic_it_reaches_tonicize_the_dominant_within_the_key() {
    let turn = &top()[0];
    let named = [&turn["home"], &turn["key"], &turn["degree"], &turn["notation"]];
    assert_eq!(named, [&json!("C"), &json!("G"), &json!("V"), &json!("applied_chords")]);
}

#[test]
fn a_tonicization_covers_its_chords_from_the_first_to_the_end_of_the_last() {
    let turn = &top()[0];
    assert_eq!([&turn["start"], &turn["last"], &turn["end"]], [&json!(10.0), &json!(12.0), &json!(14.0)]);
}

#[test]
fn a_tonicization_lies_inside_spans_of_the_key_around_it() {
    let document = document();
    let turn = &document["tonicizations"]["top"][0];
    let (first, last) = (turn["spans"][0].as_u64().unwrap(), turn["spans"][1].as_u64().unwrap());
    let keys: Vec<&Value> =
        (first..=last).map(|span| &document["segments"][span as usize]["reading"]["key"]).collect();
    assert!(keys.iter().all(|key| **key == turn["home"]));
}

#[test]
fn the_listener_hears_an_applied_chord_as_a_tonicization_when_it_sounds() {
    assert_eq!(top()[0]["heard"]["time"], json!(10.0));
}

#[test]
fn the_trace_names_the_rule_that_found_the_tonicization() {
    assert_eq!(top()[0]["trace"][0]["rule"], json!("tonicization.applied_chords"));
}

#[test]
fn every_rule_a_trace_names_is_in_the_catalog() {
    let document = document();
    let ids: Vec<&Value> = document["rules"].as_array().unwrap().iter().map(|rule| &rule["id"]).collect();
    assert!(ids.contains(&&document["tonicizations"]["top"][0]["trace"][0]["rule"]));
}

#[test]
fn a_tonicization_that_the_top_reading_keeps_is_held_to_the_last_moment() {
    let document = document();
    let held = document["tonicizations"]["held"].as_array().unwrap();
    let kept = held.iter().find(|turn| turn["start"] == json!(10.0) && turn["last"] == json!(12.0)).unwrap();
    let last_moment = document["slices"].as_array().unwrap().len() - 1;
    assert_eq!(kept["moments"].as_array().unwrap().last().unwrap()[1], json!(last_moment));
}
