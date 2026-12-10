//! The lines that `analyze` prints after the cadences: the first-ranked reading's phrase endings and those later
//! music revised.

use harmo::output::analysis::Status;
use harmo::output::phrases::{AlternativeOutput, PhraseEndingOutput, PhrasesOutput, PlaceOutput};
use harmo::readers::phrase::rules::{CADENCE, FERMATA, GAP, PIECE_END};

/// Returns the phrase section: a line per ending of the reading ranked first at the end, then a line per revised ending.
pub fn phrase_lines(phrases: &PhrasesOutput) -> Vec<String> {
    let mut lines = vec!["phrase endings:".to_string()];
    lines.extend(phrases.top.iter().map(ending_line));
    let revised_away =
        phrases.only_held_at_moment.iter().map(|p| format!("{}   heard at the time, revised away", place(p)));
    let revised_in =
        phrases.only_in_top.iter().map(|p| format!("{}   not heard at the time, revised in", place(p)));
    lines.extend(revised_away.chain(revised_in));
    lines
}

/// Formats an ending with a `?` when it is interpretive, the evidence that favors it, then its alternatives.
fn ending_line(ending: &PhraseEndingOutput) -> String {
    let marker = if ending.status == Status::Interpretive { "?" } else { " " };
    let evidence: Vec<String> = ending
        .trace
        .iter()
        .filter_map(|finding| match finding.rule {
            rule if rule == CADENCE.id => ending.cadence.as_ref().map(|c| format!("{} in {}", c.kind, c.key)),
            rule if rule == FERMATA.id => Some("fermata".into()),
            rule if rule == GAP.id && finding.score > 0.0 => Some("gap".into()),
            rule if rule == PIECE_END.id => Some("end of piece".into()),
            _ => None,
        })
        .collect();
    let alternatives: Vec<String> = ending.alternatives.iter().map(alternative).collect();
    let or =
        if alternatives.is_empty() { String::new() } else { format!("; or {}", alternatives.join(", ")) };
    let evidence = if evidence.is_empty() { "length and parallelism".into() } else { evidence.join(", ") };
    format!("{} {marker} {evidence}{or}", place(&ending.place))
}

fn alternative(alternative: &AlternativeOutput) -> String {
    let name =
        alternative.place.as_ref().map_or("no ending".into(), |p| format!("m{} {:.2}", p.measure, p.time));
    format!("{name} (-{:.1})", alternative.score_gap)
}

fn place(place: &PlaceOutput) -> String {
    format!("m{:<5} {:>7.2}", place.measure, place.time)
}

#[cfg(test)]
mod tests {
    use super::*;
    use harmo::readers::phrase::Finding;

    #[test]
    fn an_interpretive_ending_lists_its_evidence_and_alternatives() {
        let ending = PhraseEndingOutput {
            place: PlaceOutput { slice: 0, time: 12.0, measure: "4".into() },
            status: Status::Interpretive,
            cadence: None,
            trace: vec![Finding { rule: GAP.id, found: String::new(), score: 0.5 }],
            alternatives: vec![AlternativeOutput { place: None, score_gap: 0.4 }],
        };
        assert_eq!(ending_line(&ending), "m4       12.00 ? gap; or no ending (-0.4)");
    }
}
