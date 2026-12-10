//! The rule catalog. Each file holds the rules of one topic, and its name is prefixed by the topic.

pub mod chord_added_sixth_rival;
pub mod chord_attack;
pub mod chord_augmented_sixth;
pub mod chord_bass;
pub mod chord_bass_arrival;
pub mod chord_bass_note;
pub mod chord_bass_restruck;
pub mod chord_bass_rivals;
pub mod chord_cadential_bass;
pub mod chord_cadential_dominant;
pub mod chord_completeness;
pub mod chord_fit;
pub mod chord_implied_harmony;
pub mod chord_ornament_figure;
pub mod chord_passing_chord;
pub mod chord_pedal;
pub mod chord_proposal;
pub mod chord_rhythm;
pub mod chord_segmentation_rival;
pub mod chord_seventh_delay;
pub mod chord_seventh_rival;
pub mod chord_seventh_sonority;
pub mod chord_six_four;
pub mod chord_struck_triad;
pub mod chord_unheard_member;
pub mod function_arrival;
pub mod function_cadential_rival;
pub mod function_goal;
pub mod function_picardy_third;
pub mod function_progression;
pub mod function_rare_mediant;
pub mod function_seventh_style;
pub mod function_vocabulary;
pub mod key_absent_tonic;
pub mod key_cadence;
pub mod key_confirmation;
pub mod key_context;
pub mod key_held_departure;
pub mod key_held_dominant;
#[cfg(test)]
mod key_melody_scale;
pub mod key_modal_minor;
pub mod key_modulation;
pub mod key_nested_return;
pub mod key_opening_tonic;
pub mod key_phrase_close;
pub mod key_pivot;
pub mod key_profile;
pub mod key_proposal;
pub mod key_raised_fourth;
pub mod key_segment_profile;
pub mod key_signature;
pub mod key_six_four_tonicization;
pub mod key_tonic_rival;
pub mod sources;

use crate::engine::rule::Rule;

/// Returns every rule in the catalog with its default weight.
pub fn default_rules() -> Vec<Rule> {
    [
        chord_proposal::RULES,
        chord_cadential_dominant::RULES,
        function_cadential_rival::RULES,
        key_tonic_rival::RULES,
        chord_fit::RULES,
        chord_implied_harmony::RULES,
        chord_rhythm::RULES,
        chord_attack::RULES,
        chord_completeness::RULES,
        chord_passing_chord::RULES,
        chord_unheard_member::RULES,
        chord_struck_triad::RULES,
        chord_bass::RULES,
        chord_bass_note::RULES,
        chord_bass_restruck::RULES,
        chord_bass_rivals::RULES,
        chord_seventh_sonority::RULES,
        key_proposal::RULES,
        chord_seventh_delay::RULES,
        chord_seventh_rival::RULES,
        chord_added_sixth_rival::RULES,
        chord_segmentation_rival::RULES,
        key_profile::RULES,
        key_context::RULES,
        key_segment_profile::RULES,
        key_signature::RULES,
        key_modulation::RULES,
        key_held_departure::RULES,
        key_nested_return::RULES,
        key_pivot::RULES,
        key_cadence::RULES,
        key_six_four_tonicization::RULES,
        key_held_dominant::RULES,
        key_raised_fourth::RULES,
        key_confirmation::RULES,
        key_absent_tonic::RULES,
        key_phrase_close::RULES,
        key_opening_tonic::RULES,
        function_vocabulary::RULES,
        function_progression::RULES,
        function_goal::RULES,
        chord_augmented_sixth::RULES,
        function_picardy_third::RULES,
        function_seventh_style::RULES,
        function_rare_mediant::RULES,
        chord_six_four::RULES,
        chord_cadential_bass::RULES,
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
