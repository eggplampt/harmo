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
