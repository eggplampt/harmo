//! Tests of `harmo::rules`.

mod chord;
mod earlier_music;
mod function;
mod key;

use harmo::engine::rule::{Param, Rule};
use harmo::rules::*;

#[test]
fn every_parameter_is_read_from_its_own_position() {
    let is_in_place = |rule: &Rule| rule.params.iter().enumerate().all(|(i, p)| p.index == i);
    assert!(default_rules().iter().all(is_in_place));
}

#[test]
fn every_principle_points_to_one_of_its_rules_citations() {
    let is_cited = |rule: &Rule| rule.principles.iter().all(|p| p.citation < rule.citations.len());
    assert!(default_rules().iter().all(is_cited));
}

#[test]
fn every_weighted_rule_that_reports_findings_states_its_principle() {
    let unstated: Vec<&str> = default_rules()
        .iter()
        .filter(|rule| {
            rule.default_weight != 0.0 && !rule.explainers.is_empty() && rule.principles.is_empty()
        })
        .map(|rule| rule.id)
        .collect();
    assert!(unstated.is_empty(), "{unstated:?}");
}

/// Returns the rules whose hook receives the state of another layer than that of the rule's topic.
fn rules_outside_their_layer() -> Vec<&'static str> {
    let is_outside = |rule: &&Rule| rule.hooks.iter().any(|hook| hook.layer() != rule.topic.layer());
    default_rules().iter().filter(is_outside).map(|rule| rule.id).collect()
}

#[test]
fn every_rule_hooks_into_its_own_layer() {
    assert!(rules_outside_their_layer().is_empty());
}

/// Returns `<id>.<name>` of every parameter, of the rules and of the kinds of memory, whose provenance names no
/// basis.
fn parameters_without_basis() -> Vec<String> {
    let rules = default_rules().into_iter().flat_map(|rule| rule.params.iter().map(move |p| (rule.id, p)));
    let kinds = harmo::memory::KINDS.iter().flat_map(|kind| kind.params.iter().map(move |p| (kind.id, p)));
    let unbased =
        |(id, param): (&str, &Param)| param.basis().is_none().then(|| format!("{id}.{}", param.name));
    rules.chain(kinds).filter_map(unbased).collect()
}

#[test]
fn every_parameter_states_what_its_value_rests_on() {
    assert_eq!(parameters_without_basis(), Vec::<String>::new());
}
