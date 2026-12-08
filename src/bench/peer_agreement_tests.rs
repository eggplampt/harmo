use super::*;
use crate::pitch::tpc_from_name;
use crate::theory::chord::{Chord, Quality};
use crate::theory::key::Key;

fn label(key: &str, root: &str) -> Label {
    let chord = Chord::new(tpc_from_name(root).unwrap(), Quality::Major);
    Label::new(Key::parse(key, "major").unwrap(), None, chord, chord.root)
}

/// Adds a frame on which full eq matches exactly the pairs that match exactly.
fn add(counts: &mut PeerCounts, top: Label, first: Label, second: Label) {
    let eq = EquivalentMatches {
        analysts: is_rn_match(&first, &second),
        top_first: is_rn_match(&top, &first),
        top_second: is_rn_match(&top, &second),
        ..Default::default()
    };
    counts.add_frame(Some(&top), (&first, &second), eq);
}

/// Two frames: the engine with both analysts, then with the second analyst against the first.
fn counts() -> PeerCounts {
    let mut counts = PeerCounts::default();
    let (tonic, dominant) = (label("C", "C"), label("C", "G"));
    add(&mut counts, tonic, tonic, tonic);
    add(&mut counts, dominant, tonic, dominant);
    counts
}

fn departures(summary: &PeerSummary, kind: &str) -> DepartureRates {
    summary.departures.iter().find(|d| d.kind == kind).unwrap().clone()
}

#[test]
fn the_engine_is_compared_with_each_analyst() {
    let rates = counts().summary().rates[0];
    assert_eq!((rates.engine_first, rates.engine_second), (0.5, 1.0));
}

#[test]
fn the_gap_is_the_analysts_rate_less_the_engines_mean_rate() {
    assert_eq!(counts().summary().rates[0].gap(), 0.5 - 0.75);
}

#[test]
fn matching_either_analyst_counts_a_frame_once() {
    assert_eq!(counts().summary().rates[0].engine_either, 1.0);
}

#[test]
fn full_eq_takes_its_matches_as_given() {
    let mut counts = PeerCounts::default();
    let eq = EquivalentMatches { analysts: true, top_first: true, top_second: true, ..Default::default() };
    counts.add_frame(Some(&label("C", "G")), (&label("C", "C"), &label("C", "F")), eq);
    assert_eq!(counts.summary().full_eq().unwrap().all, 1.0);
}

#[test]
fn a_departure_is_a_share_of_the_comparisons_with_an_analyst() {
    assert_eq!(departures(&counts().summary(), "root: a fifth away").engine, 0.25);
}

#[test]
fn a_departure_that_matches_the_other_analyst_is_shared() {
    assert_eq!(counts().summary().shared_share(), 1.0);
}

#[test]
fn the_analysts_departures_count_each_against_the_other() {
    assert_eq!(departures(&counts().summary(), "root: a fifth away").analysts, 0.5);
}

#[test]
fn departures_within_the_analysts_own_rate_are_not_in_excess() {
    assert_eq!(counts().summary().excess_departures(), 0.0);
}

#[test]
fn independent_readers_all_match_at_the_product_of_their_rates() {
    let rates =
        PeerRates { analysts: 0.81, engine_first: 0.72, engine_second: 0.72, engine_either: 0.0, all: 0.0 };
    assert!((rates.all_if_independent() - 0.648).abs() < 1e-9);
}

#[test]
fn merging_adds_frames_and_departures() {
    let mut merged = counts();
    merged.merge(&counts());
    assert_eq!(merged.summary().frames, 4);
}

#[test]
fn an_infinite_ratio_bound_survives_saving_and_loading() {
    let mut summary = PeerCounts::default().summary();
    summary.set_ratio_intervals(&[Interval { change: 1.0, low: 0.5, high: f64::INFINITY }]);
    let json = serde_json::to_string(&summary).unwrap();
    let loaded: PeerSummary = serde_json::from_str(&json).unwrap();
    assert_eq!(loaded.departures[0].ratio_interval, Some([Some(0.5), None]));
}
