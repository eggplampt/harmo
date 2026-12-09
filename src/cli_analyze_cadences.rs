//! The lines that `analyze` prints after the spans: the first-ranked reading's cadences and those later music revised.

use crate::cadence::judgment::Role;
use crate::output::analysis::Status;
use crate::output::cadence_alternatives::Ranked;
use crate::output::cadences::{CadenceOutput, CadencePlaceOutput, CadencesOutput};

/// Returns the cadence section: a line per cadence of the reading ranked first at the end, then a line per revised cadence.
pub fn cadence_lines(cadences: &CadencesOutput) -> Vec<String> {
    let mut lines = vec!["cadences:".to_string()];
    lines.extend(cadences.top.iter().map(cadence_line));
    let revised_away =
        cadences.only_held_at_moment.iter().map(|c| revised_line(c, "heard at the time, revised away"));
    let revised_in =
        cadences.only_in_top.iter().map(|c| revised_line(c, "not heard at the time, revised in"));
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
    let ended = cadence.chords.iter().filter(|c| c.role != Role::Beginning);
    let chords: Vec<String> = ended.map(|c| in_key(&c.figure, &c.key)).collect();
    let alternatives: Vec<String> = cadence.alternatives.iter().map(alternative).collect();
    let or =
        if alternatives.is_empty() { String::new() } else { format!("; or {}", alternatives.join(", ")) };
    format!("{} {marker} {}: {}{or}", place(&cadence.place), name(&cadence.place), chords.join(" "))
}

fn revised_line(cadence: &CadencePlaceOutput, how: &str) -> String {
    format!("{}   {}: {how}", place(cadence), name(cadence))
}

/// Formats an alternative: a cadence its own reading may make, with where it arrives, or another
/// hypothesis's reading with its score gap and, for no cadence, the rule that rejected one.
fn alternative(ranked: &Ranked) -> String {
    let name = ranked.cadence.as_ref().map_or("no cadence".into(), |c| format!("{} in {}", c.kind, c.key));
    if ranked.within_reading {
        let time = ranked.time.map_or(String::new(), |t| format!(" at {t:.2}"));
        return format!("{name}{time} (same reading)");
    }
    match (&ranked.cadence, ranked.trace.first()) {
        (None, Some(why)) => format!("{name} (-{:.1}, {})", ranked.score_gap, why.rule),
        _ => format!("{name} (-{:.1})", ranked.score_gap),
    }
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
