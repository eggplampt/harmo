use super::*;
use crate::cadence::CadenceKind;
use crate::score::slicing::SliceNote;
use crate::theory::key::{Key, Mode};

/// A slice of one melody note (or a rest when `midi` is `None`) in 4/4, attacked unless `held`.
fn slice(start: f64, duration: f64, midi: Option<i32>, held: bool) -> Slice {
    let note = |midi: i32| SliceNote { tpc: 0, midi, attacked: !held, onset_level: 0 };
    Slice {
        start,
        duration,
        notes: midi.map(note).into_iter().collect(),
        measure: (start / 4.0) as usize,
        metric_level: 0,
        phrase: 0,
        key_signature: None,
    }
}

/// Four quarter notes, a half note and a quarter rest, then a quarter note.
fn melody() -> Vec<Slice> {
    let mut slices: Vec<Slice> = (0..4).map(|i| slice(i as f64, 1.0, Some(60 + i), false)).collect();
    slices.push(slice(4.0, 2.0, Some(64), false));
    slices.push(slice(6.0, 1.0, None, false));
    slices.push(slice(7.0, 1.0, Some(62), false));
    slices
}

#[test]
fn the_gap_after_a_note_adds_the_rest_to_the_time_between_onsets() {
    let gap = candidates(&melody(), &[])[4].gap.unwrap();
    assert_eq!(gap.onset_interval + gap.rest, 2.0 + 0.0);
}

#[test]
fn the_gap_is_heard_no_further_than_the_look_ahead() {
    let gap = candidates(&melody(), &[])[4].gap.unwrap();
    assert_eq!(gap.onset_interval, LOOK_AHEAD);
}

#[test]
fn the_gap_counts_the_rest_before_the_next_note() {
    let mut slices = melody();
    slices[4].duration = 1.0;
    slices.insert(5, slice(5.0, 1.0, None, false));
    let gap = candidates(&slices, &[])[4].gap.unwrap();
    assert_eq!(gap.rest, 1.0);
}

#[test]
fn a_cadence_where_no_melody_note_begins_is_a_candidate() {
    let mut slices = melody();
    slices[2].notes[0].attacked = false;
    let cadence = Cadence { slice: 2, kind: CadenceKind::Pac, key: Key::new(0, Mode::Major) };
    assert!(candidates(&slices, &[cadence]).iter().any(|c| c.slice == 2 && c.gap.is_none()));
}

#[test]
fn the_last_note_before_a_fermata_ends_has_the_fermata() {
    let mut slices = melody();
    for slice in &mut slices[5..] {
        slice.phrase = 1;
    }
    let marked: Vec<usize> =
        candidates(&slices, &[]).iter().filter(|c| c.has_fermata).map(|c| c.slice).collect();
    assert_eq!(marked, vec![4]);
}

#[test]
fn a_candidate_knows_its_distance_to_the_next_barline() {
    assert_eq!(candidates(&melody(), &[])[3].before_barline, 1.0);
}
