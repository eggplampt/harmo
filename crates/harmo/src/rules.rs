//! The rule catalog. Each file holds the rules of one topic, and its name is prefixed by the topic.

pub mod chord;
pub mod function;
pub mod key;
pub mod sources;

use crate::engine::rule::Rule;

/// Returns every rule in the catalog with its default weight.
pub fn default_rules() -> Vec<Rule> {
    [
        chord::proposal::RULES,
        chord::cadential::dominant::RULES,
        function::cadential_rival::RULES,
        key::tonic_rival::RULES,
        chord::fit::RULES,
        chord::implied_harmony::RULES,
        chord::rhythm::RULES,
        chord::attack::RULES,
        chord::completeness::RULES,
        chord::unheard_member::RULES,
        chord::struck_triad::RULES,
        chord::bass::RULES,
        chord::bass::note::RULES,
        chord::bass::restruck::RULES,
        chord::bass::rivals::RULES,
        chord::seventh::sonority::RULES,
        key::proposal::RULES,
        chord::seventh::delay::RULES,
        chord::seventh::rival::RULES,
        chord::added_sixth_rival::RULES,
        chord::segmentation_rival::RULES,
        key::profile::RULES,
        key::context::RULES,
        key::segment_profile::RULES,
        key::signature::RULES,
        key::modulation::RULES,
        key::held::departure::RULES,
        key::nested_return::RULES,
        key::pivot::RULES,
        key::cadence::RULES,
        key::six_four_tonicization::RULES,
        key::held::dominant::RULES,
        key::raised_fourth::RULES,
        key::confirmation::RULES,
        key::absent_tonic::RULES,
        key::phrase_close::RULES,
        key::opening_tonic::RULES,
        function::vocabulary::RULES,
        function::progression::RULES,
        function::goal::RULES,
        chord::augmented_sixth::RULES,
        function::picardy_third::RULES,
        function::seventh_style::RULES,
        function::rare_mediant::RULES,
        chord::six_four::RULES,
        chord::cadential::bass::RULES,
    ]
    .concat()
}

#[cfg(test)]
mod earlier_music_tests;

#[cfg(test)]
mod tests {
    use super::*;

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

    #[test]
    fn every_parameter_states_where_its_value_comes_from() {
        let has_provenance = |rule: &Rule| rule.params.iter().all(|p| !p.provenance.is_empty());
        assert!(default_rules().iter().all(has_provenance));
    }
}
