//! The lines that `analyze` prints after the spans: the top reading's cadences and those later music revised.

use crate::output::analysis::Status;
use crate::output::cadence_alternatives::Ranked;
use crate::output::cadences::{CadenceOutput, CadencePlaceOutput, CadencesOutput};

/// Returns the cadence section: a line per cadence of the top reading, then a line per revised cadence.
pub fn cadence_lines(cadences: &CadencesOutput) -> Vec<String> {
    let mut lines = vec!["cadences:".to_string()];
    lines.extend(cadences.top.iter().map(cadence_line));
    let revised_away =
        cadences.only_held_at_moment.iter().map(|c| revised_line(c, "held at the moment, revised away"));
    let revised_in =
        cadences.only_in_top.iter().map(|c| revised_line(c, "not held at the moment, revised in"));
    lines.extend(revised_away.chain(revised_in));
    lines
}

/// Formats a cadence with a `?` when it is interpretive, its chords, then its alternatives.
fn cadence_line(cadence: &CadenceOutput) -> String {
    let marker = if cadence.status == Status::Interpretive { "?" } else { " " };
    let key = &cadence.place.cadence.key;
    let in_key = |figure: &str, chord_key: &str| {
        if chord_key == key { figure.to_string() } else { format!("{figure} in {chord_key}") }
    };
    let chords: Vec<String> = cadence.chords.iter().map(|c| in_key(&c.figure, &c.key)).collect();
    let alternatives: Vec<String> = cadence.alternatives.iter().map(alternative).collect();
    let or =
        if alternatives.is_empty() { String::new() } else { format!("; or {}", alternatives.join(", ")) };
    format!("{} {marker} {}: {}{or}", place(&cadence.place), name(&cadence.place), chords.join(" "))
}

fn revised_line(cadence: &CadencePlaceOutput, how: &str) -> String {
    format!("{}   {}: {how}", place(cadence), name(cadence))
}

fn alternative(ranked: &Ranked) -> String {
    let name = ranked.cadence.as_ref().map_or("no cadence".into(), |c| format!("{} in {}", c.kind, c.key));
    format!("{name} (-{:.1})", ranked.score_gap)
}

fn place(cadence: &CadencePlaceOutput) -> String {
    format!("m{:<5} {:>7.2}", cadence.measure, cadence.time)
}

fn name(cadence: &CadencePlaceOutput) -> String {
    format!("{} in {}", cadence.cadence.kind, cadence.cadence.key)
}

#[cfg(test)]
#[path = "cli_analyze_cadences_tests.rs"]
mod tests;
