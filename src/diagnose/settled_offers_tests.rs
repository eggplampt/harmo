use crate::bench::equivalence::{ExpertEquivalents, FrameSounds};
use crate::bench::frames::{FRAME, frame_slices};
use crate::bench::offered_counts::OfferedCounts;
use crate::bench::practical::Category;
use crate::bench::runner::{BenchPiece, EvalConfig, evaluate_piece, now_frames};
use crate::diagnose::summary::{PieceDiagnosis, diagnose_pieces};
use crate::engine::ruleset::{RuleSet, Weights};
use crate::engine::search::analyze;
use crate::rules::default_rules;
use crate::score::musicxml::read_score;
use crate::score::slicing::slice_score;
use std::path::Path;

const FIXTURES: [&str; 2] = ["tests/fixtures/cadence.musicxml", "tests/fixtures/modulation.musicxml"];

/// A fixture piece whose expert labels are the readings the engine holds at once, in reverse order, so that the
/// readings offered are judged against labels that often differ from them, and some are listed out of order.
fn piece(path: &str, rules: &RuleSet) -> BenchPiece {
    let score = read_score(Path::new(path)).unwrap();
    let slices = slice_score(&score);
    let frames = (score.end() / FRAME).ceil() as usize;
    let sounds = FrameSounds::new(&slices, &frame_slices(&slices, frames));
    let mut piece = BenchPiece {
        id: path.into(),
        sets: vec![],
        slices,
        measures: score.measures,
        analyses: vec![("main".into(), vec![None; frames])],
        sounds,
        equivalents: vec![],
        cadence_labels: None,
        phrase_ends: None,
        second_phrase_ends: None,
        melody: vec![],
        surface: vec![None; frames],
    };
    let analysis = analyze(&piece.slices, rules, &EvalConfig::default().engine);
    let at_once = EvalConfig { offer_lag: 0.0, ..EvalConfig::default() };
    let mut labels = now_frames(&analysis, &piece, frames, &at_once);
    labels.reverse();
    piece.equivalents = vec![ExpertEquivalents::new(&labels, &piece.sounds)];
    piece.analyses[0].1 = labels;
    piece
}

/// The bench's counts of the readings offered and the diagnosis of the same piece.
fn bench_and_diagnosis(path: &str) -> (OfferedCounts, PieceDiagnosis) {
    let rules = RuleSet::new(default_rules(), &Weights::new()).unwrap();
    let piece = piece(path, &rules);
    let config = EvalConfig::default();
    let bench = evaluate_piece(&piece, &rules, &config).offered;
    (bench, diagnose_pieces(std::slice::from_ref(&piece), &rules, &config).remove(0))
}

#[test]
fn the_alternatives_by_kind_add_up_to_the_bench_alternatives() {
    for path in FIXTURES {
        let (bench, diagnosis) = bench_and_diagnosis(path);
        let total = diagnosis.alternatives.total();
        let ours = (total.whole, total.key_unexplained, total.chord_unexplained);
        let theirs = (bench.alternatives.whole, bench.alternatives.key[3], bench.alternatives.chord[3]);
        assert_eq!(ours, theirs, "{path}");
    }
}

#[test]
fn the_moments_misordered_by_kind_add_up_to_the_bench_count() {
    for path in FIXTURES {
        let (bench, diagnosis) = bench_and_diagnosis(path);
        assert_eq!(diagnosis.alternatives.total().misordered, bench.misordered, "{path}");
    }
}

#[test]
fn the_best_offered_agrees_with_the_bench() {
    for path in FIXTURES {
        let (bench, diagnosis) = bench_and_diagnosis(path);
        assert_eq!(diagnosis.best_offered.best, bench.best.whole, "{path}");
    }
}

#[test]
fn every_frame_with_no_acceptable_reading_has_an_error_kind() {
    for path in FIXTURES {
        let (_, diagnosis) = bench_and_diagnosis(path);
        let classified: u64 = diagnosis.best_offered.kinds.values().map(|k| k.frames).sum();
        assert_eq!(classified, diagnosis.best_offered.best[Category::Unexplained as usize], "{path}");
    }
}
