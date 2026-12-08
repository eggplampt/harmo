use super::*;
use crate::phrase::score::WEIGHTS;

/// Candidates on every quarter note of `count` quarter notes, each beginning a bar.
fn quarters(count: usize) -> Vec<Candidate> {
    let candidate = |index: usize| Candidate {
        slice: index,
        time: index as f64,
        gap: None,
        cadence: None,
        has_fermata: false,
        before_barline: 4.0,
    };
    (0..count).map(candidate).collect()
}

/// The endings of the top division and those heard at the moment, given the score of ending at each candidate.
fn endings_of(endings: &[f32], evidence: Evidence) -> (Vec<usize>, Vec<usize>) {
    let candidates = quarters(endings.len());
    let phrasing = Phrasing { candidates: &candidates, endings, evidence, weights: &WEIGHTS };
    let division = phrasing.divide();
    (phrasing.top_endings(&division), phrasing.endings_now(&division))
}

const WITHOUT_SHAPE: Evidence = Evidence { cadences: true, gaps: true, shape: false, fermatas: true };

#[test]
fn without_length_or_parallelism_every_favored_ending_is_kept() {
    let (top, _) = endings_of(&[0.0, 1.0, -1.0, 1.0, 5.0], WITHOUT_SHAPE);
    assert_eq!(top, vec![1, 3, 4]);
}

#[test]
fn an_ending_heard_at_the_moment_needs_a_positive_score_without_length() {
    let (_, now) = endings_of(&[0.0, 1.0, -1.0, 0.0, 5.0], WITHOUT_SHAPE);
    assert_eq!(now, vec![1, 4]);
}

#[test]
fn the_length_rule_drops_an_ending_that_leaves_a_very_short_phrase() {
    let mut endings = vec![0.0; 33];
    endings[16] = 3.0;
    endings[17] = 0.4;
    endings[32] = 5.0;
    let (top, _) = endings_of(&endings, Evidence::ALL);
    assert_eq!(top, vec![16, 32]);
}

/// The endings held at `time`, given the score of ending at each candidate.
fn endings_held_at(endings: &[f32], evidence: Evidence, time: f64) -> Vec<usize> {
    let candidates = quarters(endings.len());
    let phrasing = Phrasing { candidates: &candidates, endings, evidence, weights: &WEIGHTS };
    phrasing.endings_held(&phrasing.divide(), time)
}

#[test]
fn an_ending_is_not_held_before_the_look_ahead_has_passed() {
    let held = endings_held_at(&[0.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0], WITHOUT_SHAPE, 5.75);
    assert_eq!(held, Vec::<usize>::new());
}

#[test]
fn an_ending_is_held_once_the_look_ahead_has_passed() {
    let held = endings_held_at(&[0.0, 0.0, 0.0, 0.0, 5.0, 0.0, 0.0], WITHOUT_SHAPE, 6.0);
    assert_eq!(held, vec![4]);
}

/// Scores with a weak ending after two quarter notes and a strong one after sixteen,
/// which the best division reaches without the weak one.
fn weak_then_strong() -> Vec<f32> {
    let mut endings = vec![-5.0; 20];
    endings[2] = 2.35;
    endings[16] = 3.0;
    endings
}

#[test]
fn a_weak_ending_is_held_while_nothing_better_has_been_heard() {
    assert_eq!(endings_held_at(&weak_then_strong(), Evidence::ALL, 4.0), vec![2]);
}

#[test]
fn a_later_stronger_ending_replaces_a_weak_one() {
    assert_eq!(endings_held_at(&weak_then_strong(), Evidence::ALL, 18.0), vec![16]);
}

/// Scores with one ending, after sixteen quarter notes, that costs a little.
fn one_costly_ending() -> Vec<f32> {
    let mut endings = vec![-5.0; 40];
    endings[16] = -0.5;
    endings
}

#[test]
fn a_costly_ending_is_not_held_while_the_phrase_after_it_is_short() {
    assert_eq!(endings_held_at(&one_costly_ending(), Evidence::ALL, 18.0), Vec::<usize>::new());
}

#[test]
fn a_phrase_grown_long_makes_an_earlier_ending_held() {
    assert_eq!(endings_held_at(&one_costly_ending(), Evidence::ALL, 32.0), vec![16]);
}

#[test]
fn once_the_last_ending_is_heard_the_endings_held_are_those_of_the_top_division() {
    let mut endings = weak_then_strong();
    endings[19] = 100.0;
    let (top, _) = endings_of(&endings, Evidence::ALL);
    assert_eq!(endings_held_at(&endings, Evidence::ALL, 21.0), top);
}
