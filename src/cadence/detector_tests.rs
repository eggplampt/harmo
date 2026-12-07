use super::*;
use crate::engine::bass::Bass;
use crate::engine::model::{ChordSegment, Function};
use crate::pitch::tpc_from_name;
use crate::score::slicing::SliceNote;
use crate::theory::chord::Chord;
use crate::theory::key::Mode;

fn tpc(name: &str) -> Tpc {
    tpc_from_name(name).unwrap()
}

fn c_major() -> Key {
    Key::new(tpc("C"), Mode::Major)
}

/// A segment of C major that opens on slice `start` with the chord on `root` over `bass`.
fn segment(start: u32, root: &str, quality: Quality, bass: &str) -> KeySegment {
    let bass = Bass { note: Some((36, tpc(bass))), ..Bass::default() };
    let heard =
        ChordSegment { chord: Chord::new(tpc(root), quality), start, duration: 1.0, members_heard: 0, bass };
    KeySegment { heard, function: Function::diatonic(c_major()) }
}

/// One slice per segment, at the given metric levels, whose highest note is `soprano`.
fn slices(levels: &[u8], soprano: &str) -> Vec<Slice> {
    let slice = |(index, level): (usize, &u8)| Slice {
        start: index as f64,
        duration: 1.0,
        notes: vec![SliceNote { tpc: tpc(soprano), midi: 72, attacked: true, onset_level: *level }],
        measure: 0,
        metric_level: *level,
        phrase: 0,
        key_signature: None,
    };
    levels.iter().enumerate().map(slice).collect()
}

fn detect_at(segments: &[KeySegment], index: usize, levels: &[u8], soprano: &str) -> Option<CadenceKind> {
    let slices = slices(levels, soprano);
    detect(&Moment { segments, index, slices: &slices }).map(|judgment| judgment.kind)
}

fn ii6() -> KeySegment {
    segment(0, "D", Quality::Minor, "F")
}

#[test]
fn dominant_seventh_to_tonic_with_the_tonic_on_top_is_perfect() {
    let segments =
        [ii6(), segment(1, "G", Quality::DominantSeventh, "G"), segment(2, "C", Quality::Major, "C")];
    assert_eq!(detect_at(&segments, 2, &[2, 2, 4], "C"), Some(CadenceKind::Pac));
}

#[test]
fn the_third_on_top_makes_the_cadence_imperfect() {
    let segments =
        [ii6(), segment(1, "G", Quality::DominantSeventh, "G"), segment(2, "C", Quality::Major, "C")];
    assert_eq!(detect_at(&segments, 2, &[2, 2, 4], "E"), Some(CadenceKind::Iac));
}

#[test]
fn the_submediant_in_place_of_the_tonic_is_deceptive() {
    let segments =
        [ii6(), segment(1, "G", Quality::DominantSeventh, "G"), segment(2, "A", Quality::Minor, "A")];
    assert_eq!(detect_at(&segments, 2, &[2, 2, 4], "C"), Some(CadenceKind::Deceptive));
}

#[test]
fn a_dominant_between_root_position_tonics_prolongs_the_tonic() {
    let segments = [
        segment(0, "C", Quality::Major, "C"),
        segment(1, "G", Quality::Major, "G"),
        segment(2, "C", Quality::Major, "C"),
    ];
    assert_eq!(detect_at(&segments, 2, &[4, 2, 4], "C"), None);
}

#[test]
fn an_inverted_dominant_makes_no_cadence() {
    let segments =
        [ii6(), segment(1, "G", Quality::DominantSeventh, "B"), segment(2, "C", Quality::Major, "C")];
    assert_eq!(detect_at(&segments, 2, &[2, 2, 4], "C"), None);
}

#[test]
fn a_tonic_on_a_weaker_beat_than_its_dominant_makes_no_cadence() {
    let segments =
        [ii6(), segment(1, "G", Quality::DominantSeventh, "G"), segment(2, "C", Quality::Major, "C")];
    assert_eq!(detect_at(&segments, 2, &[2, 2, 1], "C"), None);
}

#[test]
fn a_dominant_triad_that_has_not_resolved_is_a_half_cadence() {
    let segments = [ii6(), segment(1, "G", Quality::Major, "G")];
    assert_eq!(detect_at(&segments, 1, &[2, 4], "D"), Some(CadenceKind::Half));
}

#[test]
fn a_dominant_that_resolves_within_the_lag_is_no_half_cadence() {
    let segments = [ii6(), segment(1, "G", Quality::Major, "G"), segment(2, "C", Quality::Major, "C")];
    assert_eq!(detect_at(&segments, 1, &[2, 4, 2], "D"), None);
}

#[test]
fn a_dominant_seventh_is_no_half_cadence() {
    let segments = [ii6(), segment(1, "G", Quality::DominantSeventh, "G")];
    assert_eq!(detect_at(&segments, 1, &[2, 4], "D"), None);
}

#[test]
fn a_half_cadence_after_a_cadential_six_four_is_timed_from_the_six_four() {
    let segments = [ii6(), segment(1, "C", Quality::Major, "G"), segment(2, "G", Quality::Major, "G")];
    assert_eq!(detect_at(&segments, 2, &[2, 4, 1], "D"), Some(CadenceKind::Half));
}

#[test]
fn a_tonic_on_a_beat_as_strong_as_its_dominant_makes_a_cadence() {
    let segments =
        [ii6(), segment(1, "G", Quality::DominantSeventh, "G"), segment(2, "C", Quality::Major, "C")];
    assert_eq!(detect_at(&segments, 2, &[2, 2, 2], "C"), Some(CadenceKind::Pac));
}

#[test]
fn a_dominant_reached_from_another_key_makes_no_cadence() {
    let mut before = ii6();
    before.function = Function::diatonic(Key::new(tpc("F"), Mode::Major));
    let segments =
        [before, segment(1, "G", Quality::DominantSeventh, "G"), segment(2, "C", Quality::Major, "C")];
    assert_eq!(detect_at(&segments, 2, &[2, 2, 4], "C"), None);
}

#[test]
fn a_six_four_in_the_key_does_not_hide_an_approach_from_another_key() {
    let mut before = ii6();
    before.function = Function::diatonic(Key::new(tpc("F"), Mode::Major));
    let segments = [
        before,
        segment(1, "C", Quality::Major, "G"),
        segment(2, "G", Quality::DominantSeventh, "G"),
        segment(3, "C", Quality::Major, "C"),
    ];
    assert_eq!(detect_at(&segments, 3, &[2, 4, 2, 4], "C"), None);
}

/// V7, then ii7 over the tonic bass (suspensions), resolving to I.
fn suspended() -> [KeySegment; 4] {
    [
        ii6(),
        segment(1, "G", Quality::DominantSeventh, "G"),
        segment(2, "D", Quality::MinorSeventh, "C"),
        segment(3, "C", Quality::Major, "C"),
    ]
}

#[test]
fn suspensions_over_the_tonic_bass_arrive_with_the_bass() {
    assert_eq!(detect_at(&suspended(), 2, &[2, 2, 4, 2], "C"), Some(CadenceKind::Pac));
}

#[test]
fn suspensions_that_have_not_resolved_within_the_lag_make_no_cadence() {
    assert_eq!(detect_at(&suspended()[..3], 2, &[2, 2, 4], "C"), None);
}

#[test]
fn a_suspended_arrival_is_perfect_by_the_pitch_its_suspensions_resolve_to() {
    let mut levels = slices(&[2, 2, 4, 2], "D");
    levels[3].notes[0].tpc = tpc("E");
    let judgment = detect(&Moment { segments: &suspended(), index: 2, slices: &levels }).unwrap();
    assert_eq!(judgment.kind, CadenceKind::Iac);
}
