//! The lines that `analyze` prints after the spans: the cadences, phrase endings, key changes and tonicizations that
//! the readings offered at each moment hear there, as `bench --cadences` judges them, each with the readings that
//! hear it and a `?` where the readings offered there differ on it.

use crate::output::analysis::{AnalysisOutput, Status};
use crate::output::cadences::CadencePlaceOutput;
use crate::output::key_changes::{KeyChangeReading, PassageKind};
use crate::output::offered_events::{OfferedEvent, OfferedHearer};
use crate::output::phrases::PlaceOutput;
use crate::output::tonicizations::TonicizationReading;

/// Returns the four sections, each a heading and a line per event, with an empty line between them.
pub fn offered_sections(output: &AnalysisOutput) -> Vec<String> {
    let mut lines = section("cadences offered:", &output.cadences.offered, cadence);
    lines.push(String::new());
    lines.extend(section("phrase endings offered:", &output.phrases.offered, ending));
    lines.push(String::new());
    lines.extend(section("key changes offered:", &output.key_changes.offered, key_change));
    lines.push(String::new());
    lines.extend(section("tonicizations offered:", &output.tonicizations.offered, tonicization));
    lines
}

/// Returns a heading and a line per event: where it is, a `?` when it is open, what it is, and the readings
/// offered that hear it.
fn section<T>(heading: &str, events: &[OfferedEvent<T>], describe: fn(&T) -> Described) -> Vec<String> {
    let mut lines = vec![heading.to_string()];
    lines.extend(events.iter().map(|event| event_line(event, describe(&event.event))));
    lines
}

/// What an event is, and where.
struct Described {
    measure: String,
    time: f64,
    text: String,
}

fn event_line<T>(event: &OfferedEvent<T>, described: Described) -> String {
    let marker = if event.status == Status::Interpretive { "?" } else { " " };
    let hearers: Vec<String> = event.heard_by.iter().map(hearer).collect();
    let place = format!("m{:<5} {:>7.2}", described.measure, described.time);
    format!("{place} {marker} {}; heard by {}", described.text, hearers.join(", "))
}

/// Names a reading offered by its place in the offer list and its Roman numeral in its key.
pub fn hearer(hearer: &OfferedHearer) -> String {
    let recalled = if hearer.recalled { ", recalled" } else { "" };
    format!("{}. {} in {}{recalled}", hearer.rank, hearer.figure, hearer.key)
}

fn cadence(cadence: &CadencePlaceOutput) -> Described {
    let text = format!("{} in {}", cadence.cadence.kind, cadence.cadence.key);
    Described { measure: cadence.measure.clone(), time: cadence.time, text }
}

fn ending(place: &PlaceOutput) -> Described {
    Described { measure: place.measure.clone(), time: place.time, text: "phrase ending".into() }
}

/// Describes a key change at its pivot chord where it has one, with the chord's double label and where the new
/// key begins, and otherwise where the new key begins.
fn key_change(change: &KeyChangeReading) -> Described {
    let keys = format!("{} to {}", change.from, change.to);
    let Some(pivot) = &change.pivot else {
        let why = match change.passage {
            PassageKind::ChangeOfMode => "change of mode",
            _ => "no pivot chord (no diatonic common chord before the point of modulation)",
        };
        return Described {
            measure: change.measure.clone(),
            time: change.time,
            text: format!("{keys}: {why}"),
        };
    };
    let text = format!(
        "{keys}: pivot chord {}; {} from m{} {:.2}",
        pivot.label, change.to, change.measure, change.time
    );
    Described { measure: pivot.measure.clone(), time: pivot.time, text }
}

fn tonicization(turn: &TonicizationReading) -> Described {
    let text =
        format!("toward {}, {} of {}; last chord at {:.2}", turn.key, turn.degree, turn.home, turn.last);
    Described { measure: turn.measure.clone(), time: turn.start, text }
}

#[cfg(test)]
#[path = "cli_analyze_offered_tests.rs"]
mod tests;
