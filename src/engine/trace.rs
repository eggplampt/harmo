//! Explains a hypothesis by re-evaluating each rule along its path.
//!
//! Rules are pure, so the search stores only scores and the trace is rebuilt on demand.

use super::chord_trace::ChordTrace;
use super::finding::{ExplainerLookup, Finding, FoundNote};
use super::key_trace::KeyTrace;
use super::layers::Layers;
use super::model::KeyHypothesisId;
use super::path::SegmentReading;
use super::rule::{Hook, Topic};
use super::ruleset::RuleSet;
use super::search::Analysis;
use crate::score::slicing::Slice;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Contribution {
    pub rule: &'static str,
    pub hook: &'static str,
    pub topic: Topic,
    /// The rule's unweighted evidence, summed over the segment.
    pub raw: f32,
    pub weighted: f32,
}

/// Returns each scoring rule's contribution to one segment of a hypothesis, in rule order.
/// Each rule is evaluated again on the hypothesis of its own layer that the segment ends in.
pub fn trace_segment(
    analysis: &Analysis,
    slices: &[Slice],
    rules: &RuleSet,
    segment: &SegmentReading,
) -> Vec<Contribution> {
    trace_hooks(&analysis.layers, (slices, segment.slices), rules, segment.hypothesis, true)
}

/// Returns each scoring rule's contribution to the segment that the key hypothesis `last` ends in,
/// given the segment's span of slices, in rule order.
/// Without `with_slice_hooks`, it leaves out the slice hooks, which read only the segment's own slices.
pub fn trace_hooks(
    layers: &Layers,
    (slices, span): (&[Slice], (usize, usize)),
    rules: &RuleSet,
    last: KeyHypothesisId,
    with_slice_hooks: bool,
) -> Vec<Contribution> {
    let chord = ChordTrace::of(layers, slices, layers.key.get(last).reads, span);
    let key = KeyTrace::of(layers, slices, last, span);
    let mut contributions = Vec::new();
    let rules_with_params = rules.rules.iter().zip(&rules.weights).zip(&rules.params);
    for ((rule, &weight), params) in rules_with_params.filter(|((_, w), _)| **w != 0.0) {
        for hook in rule.hooks.iter().filter(|hook| with_slice_hooks || !hook.kind().ends_with("_slice")) {
            let raw = match *hook {
                Hook::Chord(hook) => chord.raw(hook, params),
                Hook::Key(hook) => key.raw(hook, params),
            };
            let Some(raw) = raw else {
                continue;
            };
            let (rule, kind, topic) = (rule.id, hook.kind(), rule.topic);
            contributions.push(Contribution { rule, hook: kind, topic, raw, weighted: raw * weight });
        }
    }
    contributions
}

/// Returns each slice hook's weighted contribution at each slice of the segment that the key hypothesis
/// `last` ends in, as (rule, slice index, amount), in rule order.
pub fn trace_slice_hooks(
    layers: &Layers,
    (slices, span): (&[Slice], (usize, usize)),
    rules: &RuleSet,
    last: KeyHypothesisId,
) -> Vec<(&'static str, usize, f32)> {
    let chord = ChordTrace::of(layers, slices, layers.key.get(last).reads, span);
    let key = KeyTrace::of(layers, slices, last, span);
    let mut contributions = Vec::new();
    let rules_with_params = rules.rules.iter().zip(&rules.weights).zip(&rules.params);
    for ((rule, &weight), params) in rules_with_params.filter(|((_, w), _)| **w != 0.0) {
        for hook in rule.hooks {
            let raws = match *hook {
                Hook::Chord(hook) => chord.raw_by_slice(hook, params),
                Hook::Key(hook) => key.raw_by_slice(hook, params),
            };
            let at_slices = raws.into_iter().flatten().enumerate();
            contributions.extend(at_slices.map(|(offset, raw)| (rule.id, span.0 + offset, raw * weight)));
        }
    }
    contributions
}

/// The member names of a chord, in the order root, third, fifth, seventh.
const MEMBERS: [&str; 4] = ["root", "third", "fifth", "seventh"];

/// Returns what each rule that reports findings found in the segment that the key hypothesis `last` ends in,
/// given the segment's span of slices, in rule order.
/// Each rule is run as the search ran it, so a finding's evidence is part of the rule's contribution.
/// The bass that the bass rules decided is reported under the first rule with a bass hook.
pub fn trace_findings(
    layers: &Layers,
    (slices, span): (&[Slice], (usize, usize)),
    (rules, explainers): (&RuleSet, ExplainerLookup),
    last: KeyHypothesisId,
) -> Vec<Finding> {
    let chord = ChordTrace::of(layers, slices, layers.key.get(last).reads, span);
    let key = KeyTrace::of(layers, slices, last, span);
    let mut all = Vec::new();
    let rules_with_params = rules.rules.iter().zip(&rules.weights).zip(&rules.params);
    for ((rule, &weight), params) in rules_with_params.filter(|((_, w), _)| **w != 0.0) {
        let mut found = Vec::new();
        for &explainer in explainers(rule.id) {
            let _ = chord
                .explain(explainer, params, &mut found)
                .or_else(|| key.explain(explainer, params, &mut found));
        }
        let is_bass_rule =
            rule.hooks.iter().any(|h| matches!(h, Hook::Chord(super::chord_hooks::ChordHook::Bass(_))));
        let bass =
            chord.bass_note().filter(|_| is_bass_rule && !all.iter().any(|f: &Finding| f.kind == "bass"));
        if let Some((slice, index, member)) = bass {
            found.push(Finding::new("bass", 0.0).at(slice).note(slice, index, MEMBERS[member]));
        }
        for finding in &mut found {
            finding.rule = rule.id;
            finding.weighted = finding.raw * weight;
            finding.slice = finding.slice.or(Some(span.0));
            finding.found_notes = finding.notes.iter().map(|&n| found_note(slices, n)).collect();
        }
        all.extend(merged(found));
    }
    all
}

/// Merges each run of findings that name no notes and are alike but for their slice,
/// such as a rule's finding at every slice of one measure, into one finding with a `last_slice`.
fn merged(findings: Vec<Finding>) -> Vec<Finding> {
    let mut kept: Vec<Finding> = Vec::new();
    for finding in findings {
        let alike = |last: &Finding| {
            last.notes.is_empty()
                && finding.notes.is_empty()
                && last.kind == finding.kind
                && last.values.iter().filter(|(k, _)| **k != "last_slice").eq(finding.values.iter())
                && last.conditions == finding.conditions
        };
        match kept.last_mut() {
            Some(last) if alike(last) => {
                last.raw += finding.raw;
                last.weighted += finding.weighted;
                last.values.insert("last_slice", finding.slice.into());
            }
            _ => kept.push(finding),
        }
    }
    kept
}

/// Describes a note of a slice, with where it began.
fn found_note(slices: &[Slice], (slice, index, role): (usize, usize, &'static str)) -> FoundNote {
    let note = slices[slice].notes[index];
    let mut onset_slice = slice;
    let same = |s: &Slice| s.notes.iter().find(|n| n.midi == note.midi && n.part == note.part).copied();
    while onset_slice > 0
        && same(&slices[onset_slice]).is_some_and(|n| !n.attacked)
        && same(&slices[onset_slice - 1]).is_some()
    {
        onset_slice -= 1;
    }
    let octave = note.midi.div_euclid(12) - 1;
    FoundNote {
        slice,
        name: format!("{}{}", crate::pitch::tpc_name(note.tpc), octave),
        midi: note.midi,
        onset: slices[onset_slice].start,
        part: note.part,
        melody: note.melody,
        role,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::chord_hooks::ChordHistory;
    use crate::engine::exits::{chord_close, key_close};
    use crate::engine::key_contexts::KeyHistory;
    use crate::engine::model::KeyHypothesisId;
    use crate::engine::path::segments_of;
    use crate::engine::rule::Layer;
    use crate::engine::search::{Config, analyze};
    use crate::engine::test_layers::i_v_i;

    /// For each hypothesis at the end of I–V–I,
    /// returns its trace's weighted sum in the given layer beside the score it should equal:
    /// the ranking score for both layers together,
    /// or for one layer, that layer's hypothesis's score plus the close of its last segment.
    fn sums(layer: Option<Layer>) -> Vec<(f32, f32)> {
        let (slices, rules) =
            (i_v_i(), RuleSet::new(crate::rules::default_rules(), &Default::default()).unwrap());
        let analysis = analyze(&slices, &rules, &Config::default());
        let layer_of = |id: &str| rules.rules.iter().find(|r| r.id == id).unwrap().layer();
        let traced = |hypothesis: KeyHypothesisId| -> f32 {
            let segments = segments_of(&analysis, &slices, hypothesis);
            let contributions = segments.iter().flat_map(|s| trace_segment(&analysis, &slices, &rules, s));
            contributions.filter(|c| layer.is_none_or(|l| layer_of(c.rule) == l)).map(|c| c.weighted).sum()
        };
        let expected = |&(hypothesis, score): &(KeyHypothesisId, f32)| match layer {
            Some(Layer::Chord) => {
                let chord_hypothesis = analysis.layers.chord_hypothesis_of(hypothesis);
                let reads = analysis.layers.key.get(hypothesis).reads;
                let history = ChordHistory::new(&analysis.layers, &slices, reads);
                chord_hypothesis.score + chord_close(history, &chord_hypothesis.unit, slices.len(), &rules)
            }
            Some(Layer::Key) => {
                let segment = analysis.layers.segment(hypothesis);
                let own = analysis.layers.key.get(hypothesis).score;
                let history = KeyHistory::new(&analysis.layers, &slices, hypothesis);
                own + key_close(history, &segment, slices.len(), &rules)
            }
            None => score,
        };
        analysis.settled.iter().map(|entry| (traced(entry.0), expected(entry))).collect()
    }

    fn agree(pairs: &[(f32, f32)]) -> bool {
        !pairs.is_empty()
            && pairs.iter().all(|(traced, score)| (traced - score).abs() < 1e-3 * score.abs().max(1.0))
    }

    /// For every segment of every hypothesis at the end of I–V–I and every rule that reports findings,
    /// returns the rule's traced evidence beside the sum of its findings' evidence.
    fn findings_beside_traces() -> Vec<(f32, f32)> {
        let (slices, rules) =
            (i_v_i(), RuleSet::new(crate::rules::default_rules(), &Default::default()).unwrap());
        let analysis = analyze(&slices, &rules, &Config::default());
        let explainers = crate::rules::explainers::explainers;
        let mut pairs = Vec::new();
        for &(hypothesis, _) in &analysis.settled {
            for segment in segments_of(&analysis, &slices, hypothesis) {
                let traced = trace_segment(&analysis, &slices, &rules, &segment);
                let found = trace_findings(
                    &analysis.layers,
                    (&slices, segment.slices),
                    (&rules, explainers),
                    segment.hypothesis,
                );
                for rule in rules.rules.iter().filter(|r| !explainers(r.id).is_empty()) {
                    let raw = traced.iter().filter(|c| c.rule == rule.id).map(|c| c.raw).sum();
                    pairs.push((raw, found.iter().filter(|f| f.rule == rule.id).map(|f| f.raw).sum()));
                }
            }
        }
        pairs
    }

    #[test]
    fn the_findings_of_a_rule_sum_to_its_traced_evidence() {
        assert!(agree(&findings_beside_traces()));
    }

    #[test]
    fn a_trace_sums_to_the_ranking_score_of_every_final_hypothesis() {
        assert!(agree(&sums(None)));
    }

    #[test]
    fn the_chord_layer_of_a_trace_sums_to_the_chord_hypothesis_score_and_its_last_close() {
        assert!(agree(&sums(Some(Layer::Chord))));
    }

    #[test]
    fn the_key_layer_of_a_trace_sums_to_the_key_hypothesis_score_and_its_last_close() {
        assert!(agree(&sums(Some(Layer::Key))));
    }
}
