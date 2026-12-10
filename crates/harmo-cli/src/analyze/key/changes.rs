//! The lines that `analyze` prints last: the first-ranked reading's key changes, each with its pivot chord
//! or the reason it has none.

use harmo::output::key::changes::{KeyChangeOutput, KeyChangesOutput, PassageKind};

/// Returns the key change section: a line per key change of the reading ranked first at the end.
pub fn key_change_lines(key_changes: &KeyChangesOutput) -> Vec<String> {
    let mut lines = vec!["key changes:".to_string()];
    lines.extend(key_changes.top.iter().map(key_change_line));
    lines
}

/// Formats a key change. One with a pivot chord is placed at that chord and gives its double label,
/// where the new key begins and when the listener first heard the chord as the pivot.
/// Any other is placed where the new key begins.
fn key_change_line(output: &KeyChangeOutput) -> String {
    let change = &output.change;
    let keys = format!("{} to {}", change.from, change.to);
    let Some(pivot) = &change.pivot else {
        let why = match change.passage {
            PassageKind::ChangeOfMode => "change of mode",
            _ => "no pivot chord (no diatonic common chord before the point of modulation)",
        };
        return format!("{}   {keys}: {why}", place(&change.measure, change.time));
    };
    let heard = output.heard.as_ref().map_or(String::new(), |heard| {
        format!("; first heard as the pivot at {}", place_inline(&heard.measure, heard.time))
    });
    format!(
        "{}   {keys}: pivot chord {}; {} from {}{heard}",
        place(&pivot.measure, pivot.time),
        pivot.label,
        change.to,
        place_inline(&change.measure, change.time)
    )
}

fn place(measure: &str, time: f64) -> String {
    format!("m{measure:<5} {time:>7.2}")
}

fn place_inline(measure: &str, time: f64) -> String {
    format!("m{measure} {time:.2}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use harmo::output::key::changes::{KeyChangeReading, PivotOutput};
    use harmo::output::phrases::PlaceOutput;

    fn key_change(passage: PassageKind, pivot: Option<PivotOutput>) -> KeyChangeOutput {
        KeyChangeOutput {
            change: KeyChangeReading {
                time: 18.0,
                measure: "5".into(),
                from: "C".into(),
                to: "G".into(),
                passage,
                pivot,
            },
            span: 7,
            pivot_span: None,
            trace: vec![],
            heard: Some(PlaceOutput { slice: 30, time: 18.5, measure: "5".into() }),
        }
    }

    #[test]
    fn a_pivot_is_printed_as_a_double_label_with_when_it_was_heard() {
        let pivot = PivotOutput {
            time: 16.0,
            measure: "5".into(),
            chord: "CM".into(),
            from_figure: "I".into(),
            to_figure: "IV".into(),
            label: "C: I = G: IV".into(),
        };
        assert_eq!(
            key_change_line(&key_change(PassageKind::Pivot, Some(pivot))),
            "m5       16.00   C to G: pivot chord C: I = G: IV; G from m5 18.00; first heard as the pivot at m5 18.50"
        );
    }

    #[test]
    fn a_change_without_a_common_chord_says_so() {
        assert_eq!(
            key_change_line(&key_change(PassageKind::NoCommonChord, None)),
            "m5       18.00   C to G: no pivot chord (no diatonic common chord before the point of modulation)"
        );
    }

    #[test]
    fn a_change_of_mode_is_named() {
        assert_eq!(
            key_change_line(&key_change(PassageKind::ChangeOfMode, None)),
            "m5       18.00   C to G: change of mode"
        );
    }
}
