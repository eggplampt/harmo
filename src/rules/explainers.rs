//! The rules that report what they found as they score, by rule id.
//! Each explainer runs the same function as the rule's hook, with a recorder in place of `Silent`.

use super::{
    chord_completeness, chord_fit, function_goal, function_progression, key_confirmation, key_modulation,
};
use super::{key_context, key_held_departure, key_segment_profile, key_signature};
use crate::engine::finding::Explainer;

/// Returns the explainers of the rule with the given id, or none for a rule that reports no findings.
pub fn explainers(rule: &str) -> &'static [Explainer] {
    match rule {
        "chord.compatibility" => &[Explainer::ChordSlice(chord_fit::assess_compatibility)],
        "chord.ornamental_dissonance" => &[Explainer::ChordSlice(chord_fit::assess_dissonance)],
        "chord.seventh_evidence" => &[Explainer::ChordClose(chord_completeness::assess_seventh)],
        "key.segment_profile" => &[Explainer::KeySlice(key_segment_profile::assess_segment_fit)],
        "key.context_profile" => &[Explainer::KeySlice(key_context::assess_context_fit)],
        "key.signature" => &[Explainer::KeySlice(key_signature::assess_signature)],
        "key.modulation" => &[Explainer::KeyTransition(key_modulation::assess_modulation)],
        "key.unconfirmed_departure" => &[
            Explainer::KeyDeparture(key_confirmation::assess_departure),
            Explainer::KeyClose(key_confirmation::assess_confirmed_area),
        ],
        "key.held_departure" => &[
            Explainer::KeyTransition(key_held_departure::assess_held_departure),
            Explainer::KeyDeparture(key_held_departure::assess_area_left),
        ],
        "function.diatonic_preference" => &[Explainer::KeyTransition(function_progression::assess_diatonic)],
        "function.goal_reached" => &[Explainer::KeyTransition(function_goal::assess_goal)],
        _ => &[],
    }
}
