use super::*;
use crate::pitch::tpc_from_name;
use crate::theory::chord::{Chord, Quality};
use crate::theory::key::Key;

fn label(root: &str) -> Option<Label> {
    let chord = Chord::new(tpc_from_name(root).unwrap(), Quality::Major);
    Some(Label::new(Key::parse("C", "major").unwrap(), None, chord, chord.root))
}

fn frames(labels: &[(Option<Label>, usize)]) -> Vec<Option<Label>> {
    labels.iter().flat_map(|&(label, count)| vec![label; count]).collect()
}

#[test]
fn a_joint_run_ends_where_either_analysis_changes() {
    let a = frames(&[(label("C"), 16)]);
    let b = frames(&[(label("C"), 8), (label("G"), 8)]);
    assert_eq!(joint_runs(&a, &b), vec![(0, 8), (8, 16)]);
}

#[test]
fn a_joint_run_shorter_than_a_quarter_note_is_left_out() {
    let a = frames(&[(label("C"), 12)]);
    let b = frames(&[(label("C"), 8), (label("G"), 4)]);
    assert_eq!(joint_runs(&a, &b), vec![(0, 8)]);
}

#[test]
fn a_joint_run_needs_a_label_in_both_analyses() {
    assert_eq!(joint_runs(&frames(&[(label("C"), 8)]), &frames(&[(None, 8)])), vec![]);
}

#[test]
fn a_misplaced_label_comes_from_four_quarter_notes_later() {
    let main = frames(&[(label("C"), 32), (label("G"), 32)]);
    assert_eq!(misplaced_candidates(&main, &[])[0].shown[0], label("G"));
}

#[test]
fn a_label_that_another_reading_gives_is_not_misplaced() {
    let main = frames(&[(label("C"), 32), (label("G"), 32)]);
    let engine = frames(&[(label("G"), 64)]);
    assert!(misplaced_candidates(&main, &[Some(&engine)]).is_empty());
}
