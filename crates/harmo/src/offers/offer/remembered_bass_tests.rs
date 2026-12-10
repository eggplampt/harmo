use super::*;
use crate::engine::ruleset::{RuleSet, Weights};
use crate::engine::search::analyze;
use crate::engine::test_layers::slice_of;
use crate::offers::config::OfferConfig;
use crate::pitch::tpc_from_name;
use crate::rules::default_rules;
use crate::score::slicing::Slice;
use crate::theory::chord::{Chord, Quality};
use crate::theory::key::Key;

/// V in C over the bass named, as the reading offered first.
fn dominant_over(bass: &str) -> Label {
    let chord = Chord::new(tpc_from_name("G").unwrap(), Quality::Major);
    Label::new(Key::parse("C", "major").unwrap(), None, chord, tpc_from_name(bass).unwrap())
}

/// The reading offered over the remembered bass at the last slice, with V6 in C offered first.
fn offered_at_last(slices: &[Slice]) -> Option<Label> {
    let rules = RuleSet::new(default_rules(), &Weights::new()).unwrap();
    let analysis = analyze(slices, &rules, &OfferConfig::default().engine);
    let heard = Heard::at(&analysis, slices, slices.len() - 1, 0.0);
    let offered = [(KeyHypothesisId::new(0), dominant_over("B"))];
    remembered_bass_reading(&heard, &offered).map(|(_, label)| label)
}

#[test]
fn offers_the_root_remembered_under_a_left_hand_that_moved_up() {
    let slices = [slice_of(0.0, &[("G", 31)]), slice_of(1.0, &[("B", 59), ("D", 62)])];
    assert_eq!(offered_at_last(&slices), Some(dominant_over("G")));
}

#[test]
fn offers_nothing_where_the_root_was_struck_off_the_strong_beats() {
    let mut low = slice_of(0.0, &[("G", 31)]);
    low.notes[0].onset_level = 2;
    let slices = [low, slice_of(1.0, &[("B", 59), ("D", 62)])];
    assert_eq!(offered_at_last(&slices), None);
}

#[test]
fn offers_nothing_where_the_bass_moved_within_its_register() {
    let slices = [slice_of(0.0, &[("G", 43)]), slice_of(1.0, &[("B", 47), ("D", 62)])];
    assert_eq!(offered_at_last(&slices), None);
}
