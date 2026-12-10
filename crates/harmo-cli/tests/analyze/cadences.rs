use harmo::output::analysis::Status;
use harmo::output::cadences::CadenceChordOutput;
use harmo::output::cadences::CadenceOutput;
use harmo::output::cadences::CadencePlaceOutput;
use harmo::output::cadences::CadencesOutput;
use harmo::output::cadences::alternatives::CadenceReading;
use harmo::output::cadences::alternatives::Ranked;
use harmo::readers::cadence::judgment::Role;
use harmo_cli::analyze::cadences::*;

fn place_of(kind: &'static str, key: &str, measure: &str) -> CadencePlaceOutput {
    CadencePlaceOutput {
        cadence: CadenceReading { kind, key: key.into() },
        slice: 0,
        time: 44.0,
        measure: measure.into(),
    }
}

fn chord(role: Role, figure: &str, key: &str) -> CadenceChordOutput {
    CadenceChordOutput { role, time: 0.0, chord: String::new(), figure: figure.into(), key: key.into() }
}

fn pac(status: Status, alternatives: Vec<Ranked>) -> CadenceOutput {
    CadenceOutput {
        place: place_of("PAC", "C", "12"),
        status,
        chords: vec![
            chord(Role::Preceding, "IV", "G"),
            chord(Role::Dominant, "V7", "C"),
            chord(Role::Arrival, "I", "C"),
        ],
        trace: vec![],
        score_gap: Some(0.0),
        alternatives,
    }
}

fn output(top: Vec<CadenceOutput>) -> CadencesOutput {
    CadencesOutput { top, only_held_at_moment: vec![], only_in_top: vec![], held: vec![], offered: vec![] }
}

#[test]
fn an_interpretive_cadence_names_its_chords_and_alternatives() {
    let alternatives = vec![
        Ranked::implied(Some(CadenceReading { kind: "HC", key: "G".into() }), 0.62, vec![]),
        Ranked::implied(None, 1.4, vec![]),
    ];
    assert_eq!(
        cadence_lines(&output(vec![pac(Status::Interpretive, alternatives)]))[1],
        "m12      44.00 ? PAC in C: IV in G V7 I; or HC in G (-0.6), no cadence (-1.4)"
    );
}

#[test]
fn a_determined_cadence_without_alternatives_names_only_its_chords() {
    assert_eq!(
        cadence_lines(&output(vec![pac(Status::Determined, vec![])]))[1],
        "m12      44.00   PAC in C: IV in G V7 I"
    );
}

#[test]
fn a_cadence_revised_away_follows_the_top_reading_cadences() {
    let cadences = CadencesOutput { only_held_at_moment: vec![place_of("HC", "C", "23")], ..output(vec![]) };
    assert_eq!(cadence_lines(&cadences)[1], "m23      44.00   HC in C: heard at the time, revised away");
}

#[test]
fn a_cadence_revised_in_says_so() {
    let cadences = CadencesOutput { only_in_top: vec![place_of("IAC", "g", "46")], ..output(vec![]) };
    assert_eq!(cadence_lines(&cadences)[1], "m46      44.00   IAC in g: not heard at the time, revised in");
}
