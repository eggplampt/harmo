//! The trace of a cadence: the `cadence.*` rules that decided it, each with what it found.

use super::CadenceKind;
use super::chords::{STRONG_BEAT, closing_soprano, is_perfect, level};
use super::judgment::{Judgment, Role};
use super::rules::{
    APPROACH_IN_KEY, ARRIVAL_METER, AUTHENTIC_ARRIVAL, CADENTIAL_DOMINANT, DECEPTIVE_ARRIVAL,
    DECEPTIVE_PASSING, EVADED_ARRIVAL, GOAL_OF_PASSAGE, HALF_ARRIVAL, MELODIC_CLOSURE, PROLONGED_TONIC,
    RESTATED_BEGINNING, SUSPENDED_ARRIVAL,
};
use crate::engine::model::KeySegment;
use crate::pitch::tpc_name;
use crate::score::slicing::Slice;
use serde::Serialize;

/// What one rule found in deciding a cadence.
#[derive(Serialize, Clone, Debug, PartialEq)]
pub struct Finding {
    pub rule: &'static str,
    pub found: String,
}

impl Finding {
    pub fn new(rule: &'static str, found: String) -> Finding {
        Finding { rule, found }
    }
}

/// Returns the trace of each cadence of a reading, given in time order as the reader keeps them,
/// ending with what `cadence.goal_of_passage` found since the cadence before.
pub fn trace_cadences(judgments: &[Judgment], slices: &[Slice]) -> Vec<Vec<Finding>> {
    let measure = |judgment: &Judgment| slices[judgment.cadence().slice].measure;
    let traced = |(index, judgment): (usize, &Judgment)| {
        let since = index.checked_sub(1).map(|before| measure(judgment) - measure(&judgments[before]));
        let mut findings = trace(judgment, slices);
        findings.push(goal_of_passage(since, measure(judgment)));
        findings
    };
    judgments.iter().enumerate().map(traced).collect()
}

/// Returns what each rule that decided the judgment found, in the order the detector applies them.
pub fn trace(judgment: &Judgment, slices: &[Slice]) -> Vec<Finding> {
    let arrival = judgment.arrival();
    if judgment.kind == CadenceKind::Half {
        return half(judgment, slices, "neither resolved nor given a seventh in what is heard");
    }
    let key = judgment.key.name();
    let passing = judgment.chord(Role::Passing);
    let six_four = judgment.chord(Role::CadentialSixFour);
    let before = six_four.or(judgment.chord(Role::Preceding)).map_or("no chord heard".into(), describe);
    let (stage, dominant_found) = match judgment.chord(Role::Dominant) {
        Some(dominant) => (dominant, describe(dominant)),
        None => {
            let passing = passing.expect("a cadence without a dominant reads a passing chord");
            (passing, "none: a passing chord follows the six-four in the dominant's place".into())
        }
    };
    let mut findings = vec![finding(CADENTIAL_DOMINANT.id, dominant_found)];
    if judgment.chord(Role::Dominant).is_some() {
        let found = format!("before the dominant, {before}, not the root-position tonic of {key}");
        findings.push(finding(PROLONGED_TONIC.id, found));
    }
    findings.push(finding(APPROACH_IN_KEY.id, approach(judgment)));
    if let Some(passing) = passing {
        findings.push(passing_finding(judgment.kind, passing));
    }
    if judgment.kind == CadenceKind::Evaded {
        let found = format!(
            "{}, the tonic in first inversion in place of the root-position tonic",
            describe(arrival)
        );
        findings.push(finding(EVADED_ARRIVAL.id, found));
    } else if judgment.kind == CadenceKind::Deceptive {
        findings.push(finding(DECEPTIVE_ARRIVAL.id, format!("{}, in place of the tonic", describe(arrival))));
    } else if let Some(resolution) = judgment.chord(Role::Resolution) {
        let found =
            format!("{}, the tonic in the bass, resolving to {}", describe(arrival), describe(resolution));
        findings.push(finding(SUSPENDED_ARRIVAL.id, found));
        findings.push(finding(MELODIC_CLOSURE.id, melodic_closure(judgment, slices)));
    } else {
        findings.push(finding(AUTHENTIC_ARRIVAL.id, describe(arrival)));
        findings.push(finding(MELODIC_CLOSURE.id, melodic_closure(judgment, slices)));
    }
    findings
        .push(finding(ARRIVAL_METER.id, meter(slices, (arrival, "the arrival"), (stage, "the dominant"))));
    findings
}

/// Describes the chord over a passing bass that leads to a deceptive or evaded cadence.
fn passing_finding(kind: CadenceKind, passing: &KeySegment) -> Finding {
    if kind == CadenceKind::Deceptive {
        let found = format!("{}, over the raised fifth degree, passing to the submediant", describe(passing));
        finding(DECEPTIVE_PASSING.id, found)
    } else {
        let found = format!("{}, over the fourth degree, passing to the tonic's third", describe(passing));
        finding(EVADED_ARRIVAL.id, found)
    }
}

/// Describes the chord from which the dominant (or its six-four) is approached.
fn approach(judgment: &Judgment) -> String {
    let onset =
        if judgment.chord(Role::CadentialSixFour).is_some() { "its six-four" } else { "the dominant" };
    match judgment.chord(Role::Preceding) {
        Some(preceding) => {
            format!("{onset} approached from {}, in {}", describe(preceding), judgment.key.name())
        }
        None => format!("no chord heard before {onset}"),
    }
}

/// Returns the trace of a cadence that a judgment's key reading may make in its place: a half cadence on
/// the dominant of an authentic cadence, which the rules rank below the authentic cadence.
pub fn trace_alternative(judgment: &Judgment, slices: &[Slice]) -> Vec<Finding> {
    half(judgment, slices, "which may end a phrase before the music goes on, in what is heard, to its tonic")
}

fn half(judgment: &Judgment, slices: &[Slice], how: &str) -> Vec<Finding> {
    let arrival = judgment.arrival();
    let onset =
        judgment.chord(Role::CadentialSixFour).map_or((arrival, "the arrival"), |s| (s, "the six-four"));
    let before = judgment.chord(Role::Preceding).expect("a half cadence reads the chord before it");
    let Some(beginning) = judgment.chord(Role::Beginning) else {
        return vec![
            finding(HALF_ARRIVAL.id, format!("{}, {how}", describe(arrival))),
            finding(ARRIVAL_METER.id, meter(slices, onset, (before, "the chord before it"))),
        ];
    };
    let restated = format!("{}, after the dominant, restates music that began a phrase", describe(beginning));
    vec![
        finding(
            HALF_ARRIVAL.id,
            format!("{}, going on in what is heard to a tonic that begins a phrase", describe(arrival)),
        ),
        finding(RESTATED_BEGINNING.id, restated),
        finding(ARRIVAL_METER.id, meter(slices, onset, (before, "the chord before it"))),
    ]
}

fn melodic_closure(judgment: &Judgment, slices: &[Slice]) -> String {
    let closing = judgment.chord(Role::Resolution).unwrap_or(judgment.arrival());
    let top = closing_soprano(slices, closing, judgment.key).map_or("none".into(), tpc_name);
    if is_perfect(slices, closing, judgment.key) {
        format!("soprano {top}, the tonic: perfect")
    } else {
        format!("soprano {top}, not the tonic: imperfect")
    }
}

/// Describes where the cadence's final chord (or its six-four) begins in the meter.
fn meter(slices: &[Slice], onset: (&KeySegment, &str), before: (&KeySegment, &str)) -> String {
    let (onset_level, before_level) = (level(slices, onset.0), level(slices, before.0));
    if onset_level >= STRONG_BEAT {
        format!("{} begins on a strong beat", onset.1)
    } else if onset_level > before_level {
        format!("{} begins on a stronger beat than {}", onset.1, before.1)
    } else {
        format!("{} begins on a beat as strong as {}'s", onset.1, before.1)
    }
}

fn goal_of_passage(bars_since_last: Option<usize>, measure: usize) -> Finding {
    let found = match bars_since_last {
        Some(bars) => format!("{bars} bars after the cadence before"),
        None => format!("the first cadence, {measure} bars into the piece"),
    };
    finding(GOAL_OF_PASSAGE.id, found)
}

/// Describes a segment's chord, its position and its Roman numeral, such as "GMm7 in root position (V7 in C)".
pub fn describe(segment: &KeySegment) -> String {
    let (chord, label) = (segment.heard.chord, segment.label());
    let bass = segment.heard.bass_tpc();
    let position =
        if bass == chord.root { "in root position".to_string() } else { format!("over {}", tpc_name(bass)) };
    let name = format!("{}{}", tpc_name(chord.root), chord.quality.label());
    format!("{name} {position} ({} in {})", label.figure(), label.key.name())
}

fn finding(rule: &'static str, found: String) -> Finding {
    Finding { rule, found }
}

#[cfg(test)]
#[path = "trace_tests.rs"]
mod tests;
