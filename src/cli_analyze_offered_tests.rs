use super::*;
use crate::output::cadence_alternatives::CadenceReading;
use crate::output::key_changes::PivotOutput;

fn hearer_at(rank: usize, figure: &str, key: &str) -> OfferedHearer {
    OfferedHearer { rank, key: key.into(), figure: figure.into(), score_gap: 0.0, recalled: false }
}

fn offered<T>(event: T, status: Status, heard_by: Vec<OfferedHearer>) -> OfferedEvent<T> {
    let heard = PlaceOutput { slice: 9, time: 48.0, measure: "13".into() };
    OfferedEvent { event, heard_by, heard, status, in_top: false }
}

fn half_in_g() -> CadencePlaceOutput {
    CadencePlaceOutput {
        cadence: CadenceReading { kind: "HC", key: "G".into() },
        slice: 3,
        time: 44.0,
        measure: "12".into(),
    }
}

#[test]
fn an_open_cadence_is_marked_and_names_the_readings_that_hear_it() {
    let event = offered(half_in_g(), Status::Interpretive, vec![hearer_at(2, "V", "G")]);
    assert_eq!(event_line(&event, cadence(&event.event)), "m12      44.00 ? HC in G; heard by 2. V in G");
}

#[test]
fn a_recalled_reading_is_named_so() {
    let recalled = OfferedHearer { recalled: true, ..hearer_at(3, "I", "D") };
    assert_eq!(hearer(&recalled), "3. I in D, recalled");
}

#[test]
fn a_key_change_through_a_pivot_is_placed_at_the_pivot() {
    let pivot = PivotOutput {
        time: 16.0,
        measure: "5".into(),
        chord: "CM".into(),
        from_figure: "I".into(),
        to_figure: "IV".into(),
        label: "C: I = G: IV".into(),
    };
    let change = KeyChangeReading {
        time: 18.0,
        measure: "5".into(),
        from: "C".into(),
        to: "G".into(),
        passage: PassageKind::Pivot,
        pivot: Some(pivot),
    };
    let event = offered(change, Status::Determined, vec![hearer_at(1, "V", "G")]);
    assert_eq!(
        event_line(&event, key_change(&event.event)),
        "m5       16.00   C to G: pivot chord C: I = G: IV; G from m5 18.00; heard by 1. V in G"
    );
}
