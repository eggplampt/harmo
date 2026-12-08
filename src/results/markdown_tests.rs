//! Tests the results document on a small synthetic record.

use super::markdown::render;
use super::record::{Evaluation, ResultsRecord, RunHeader};
use super::set_runtime::SetRuntime;
use crate::bench::calibration::Calibration;
use crate::bench::interpretive_spans::InterpretiveSpans;
use crate::bench::key_status_analysts::AnalystKeyStatus;
use crate::bench::key_status_counts::{FrameTally, KeyStatusCounts};
use crate::bench::layer_coverage::LayerSummary;
use crate::bench::metrics::AgreementSummary;
use crate::bench::offer_delay::DelaySummary;
use crate::bench::peer_agreement::{DepartureRates, PeerRates, PeerSummary};
use crate::bench::practical::{Category, Kind};
use crate::bench::practical_counts::{FrameKinds, PracticalCounts};
use crate::bench::practice_explained::PracticeSummary;
use crate::bench::quantiles::quantiles;
use crate::bench::report::SetRecord;
use crate::bench::report_practical::STANDARD_DELAY;
use crate::bench::stability::{Changes, Stability};
use crate::bench::stability_kinds::NowKeyChanges;
use crate::diagnose::beam_diversity::BeamTally;
use crate::diagnose::flows::{FlowTally, Flows};
use crate::diagnose::key_split_tally::{KeySplitTally, SplitCounts};
use crate::diagnose::summary::SetDiagnosis;
use crate::diagnose::tally::{Example, KindTally};
use crate::diagnose::tally_class::ClassTally;
use crate::engine::search_timing::SearchTiming;

fn header() -> RunHeader {
    RunHeader {
        commit: "abc1234".into(),
        has_uncommitted_changes: false,
        date: "2026-01-01".into(),
        settings: [
            ("offer_count", 4.0),
            ("offer_margin", 4.0),
            ("key_offer_margin", 4.0),
            ("chord_offer_margin", 4.0),
            ("chord_hypotheses", 40.0),
        ]
        .into_iter()
        .map(|(name, value)| (name.to_string(), value))
        .collect(),
        weights: None,
        pieces: 2,
        failures: vec![("k311-2".into(), "no main analysis".into())],
        threads: 1,
        bench_seconds: 1.0,
        diagnose_seconds: 1.0,
        comparison_seconds: 0.0,
        total_seconds: 2.0,
    }
}

fn set_record(name: &str, agreement: Option<AgreementSummary>) -> SetRecord {
    SetRecord {
        name: name.into(),
        pieces: 1,
        frames: 8,
        rates: vec![0.5; 13],
        mean_offered: Some(3.0),
        agreement,
        equivalence_credits: Some([("timing".to_string(), 2)].into_iter().collect()),
        offer_delays: Some(vec![delays(); 3]),
        revision_window: quantiles(&[2.0, 4.0, 6.0]),
        stability: Some(stability()),
        calibration: Some(calibration()),
        interpretive_spans: Some(InterpretiveSpans { spans: 10, marked: [1, 2, 5, 9] }),
        key_status: Some(key_status()),
        surface: None,
        practical: Some(practical()),
        practical_intervals: None,
    }
}

/// Four frames: two right, one written differently and one with an unexplained chord, in the final reading
/// and at the time; the key right on three and unexplained on one; one reading offered at each, right.
fn practical() -> PracticalCounts {
    let mut counts = PracticalCounts::default();
    for kind in [Kind::Exact, Kind::Exact, Kind::Equivalent, Kind::UnexplainedChord] {
        counts.add_final(FrameKinds { main: kind, any: kind }, true);
        counts.add_at_time(STANDARD_DELAY, FrameKinds { main: kind, any: kind });
        counts.add_offered(&[Kind::Exact]);
    }
    for category in [Category::Right, Category::Right, Category::Right, Category::Unexplained] {
        counts.add_key(category);
    }
    counts
}

fn stability() -> Stability {
    Stability {
        bars: 4,
        expert: Changes { key: 1, chord: 6 },
        now: Changes { key: 2, chord: 7 },
        top: Changes { key: 1, chord: 5 },
        now_key: NowKeyChanges { within_hypothesis: 1, undone: 2 },
        settled_key: 1,
        committed_key: Default::default(),
    }
}

/// Ten frames, four of them open at the interpretive margin, with two analyses.
fn key_status() -> KeyStatusCounts {
    let tally = |frames, with| FrameTally { frames, with };
    KeyStatusCounts {
        frames: 10,
        open_by_margin: [2, 4, 8],
        open_right: tally(4, 2),
        settled_right: tally(6, 6),
        analysts: Some(AnalystKeyStatus {
            keys_differ: tally(4, 3),
            tonicization: tally(2, 2),
            same_chord: tally(1, 0),
            keys_agree: tally(6, 1),
        }),
    }
}

/// Two frames, with four whole readings at a gap of 0, one of them matching.
fn calibration() -> Calibration {
    let mut calibration = Calibration { frames: 2, ..Calibration::default() };
    calibration.lists[0].readings[0] = 4;
    calibration.lists[0].matching[0] = 1;
    calibration
}

fn delays() -> DelaySummary {
    DelaySummary {
        layer: "full".into(),
        labels: 10,
        median: Some(0.5),
        within_beat: 0.6,
        within_bar: 0.7,
        within_two_bars: 0.8,
        not_offered: 0.1,
    }
}

fn agreement() -> AgreementSummary {
    let rates = vec![0.9; 8];
    AgreementSummary {
        analyst_agreement: rates.clone(),
        target_consensus_rate: rates.clone(),
        consensus_rate: rates.clone(),
        now_consensus_rate: Some(vec![0.8; 8]),
        disagreement_coverage: rates.clone(),
        disagreement_top_matches_either: rates,
        engine_agreement: Some(vec![0.75; 8]),
        mean_offered: 3.0,
        layers: Some(LayerSummary { coverage: vec![0.5, 0.25, 0.125], mean_offered: vec![2.0, 3.0, 4.0] }),
        practice: Some(PracticeSummary {
            frames: 100,
            disagreements: 20,
            explained: [("bass".to_string(), 2), ("detail".to_string(), 5)].into_iter().collect(),
        }),
        peer: Some(peer()),
    }
}

/// The analysts agree on 90% of frames and the engine with each on 80% and 70%;
/// it departs by a root a third away four times as often as they do.
fn peer() -> PeerSummary {
    let rates =
        PeerRates { analysts: 0.9, engine_first: 0.8, engine_second: 0.7, engine_either: 0.85, all: 0.6 };
    let thirds = DepartureRates {
        kind: "root: a third away".into(),
        engine: 0.2,
        analysts: 0.05,
        engine_shared: 0.02,
        ratio_interval: Some([Some(3.0), Some(5.0)]),
    };
    PeerSummary { frames: 100, rates: vec![rates, rates], departures: vec![thirds] }
}

fn inversion_errors() -> KindTally {
    let example = Example {
        piece: "p".into(),
        measure: "4".into(),
        frames: 2,
        expert: "C: I6".into(),
        engine: "C: I".into(),
    };
    KindTally {
        group: "inversion".into(),
        frames: 2,
        equivalent: 1,
        pairs: [("I6 vs I".to_string(), 2)].into_iter().collect(),
        examples: vec![example],
    }
}

fn diagnosis() -> SetDiagnosis {
    let class = ClassTally {
        layer: "chord".into(),
        frames: 4,
        top_matches_either: 2,
        both_offered: 1,
        missing_cut_at_proposal: 3,
        ..ClassTally::default()
    };
    SetDiagnosis {
        name: "tune".into(),
        pieces: 1,
        frames: 8,
        correct: 6,
        equivalent: 7,
        credits: Default::default(),
        groups: vec![("inversion".into(), 2)],
        kinds: vec![("inversion".into(), inversion_errors())],
        bars: 2,
        expert_changes: 4,
        engine_changes: 3,
        disagreements: vec![("seventh vs triad".into(), class)],
        beam: BeamTally { slices: 2, readings: 6, chord_keys: 5, keys: 4, chords: 3, chord_hypotheses: 8 },
        key_dependence: Default::default(),
        lines: Default::default(),
        key_survival: Default::default(),
        key_onsets: Default::default(),
        missed_chords: Default::default(),
        surface: Default::default(),
        key_split: key_split(),
        flows: flows(),
    }
}

fn key_split() -> KeySplitTally {
    let parallel = SplitCounts { frames: 2, same_chord: 1, error: 1, ..SplitCounts::default() };
    let kinds = [("parallel mode".to_string(), parallel)].into_iter().collect();
    KeySplitTally { kinds, ..KeySplitTally::default() }
}

fn flows() -> FlowTally {
    let full = Flows { both_right: 5, corrected: 1, spoiled: 1, both_wrong: 1 };
    let shapes = [("in the key: only the inversion".to_string(), 1)].into();
    FlowTally { full, full_eq: full, spoiled_shapes: shapes, ..FlowTally::default() }
}

fn runtime(set: &str) -> SetRuntime {
    let search = SearchTiming { chord: 1.0, key: 2.5, shared: 0.5 };
    SetRuntime { name: set.into(), pieces: 2, search, slices: 10, chord_hypotheses: 35 }
}

fn document() -> String {
    let accuracy = vec![
        set_record("anet-test-wir", None),
        set_record("anet-test", Some(agreement())),
        set_record("agreement", Some(agreement())),
        set_record("agreement-tune", Some(agreement())),
        set_record("tune", None),
    ];
    let (runtime, diagnoses) = (vec![runtime("tune")], vec![diagnosis()]);
    render(&ResultsRecord {
        header: header(),
        accuracy,
        runtime,
        diagnoses,
        unlimited: Evaluation { accuracy: vec![], runtime: vec![] },
        uncorrected: None,
        cadences: vec![],
        phrases: vec![],
        closure: vec![],
        judged: None,
    })
}

/// Renders a document with the evaluations beside the main one:
/// one with no chord hypothesis limit, which holds `tune` as the main evaluation does,
/// and one on uncorrected labels, which holds the WiR test pieces.
fn document_with_comparisons() -> String {
    let evaluation = || Evaluation {
        accuracy: vec![set_record("tune", Some(agreement()))],
        runtime: vec![runtime("tune")],
    };
    let Evaluation { accuracy, runtime } = evaluation();
    let unlimited = evaluation();
    let uncorrected = Some(Evaluation { accuracy: vec![set_record("anet-test-wir", None)], runtime: vec![] });
    render(&ResultsRecord {
        header: header(),
        accuracy,
        runtime,
        diagnoses: vec![],
        unlimited,
        uncorrected,
        cadences: vec![],
        phrases: vec![],
        closure: vec![],
        judged: None,
    })
}

#[test]
fn renders_the_cadence_section_after_the_listener() {
    let text = document();
    assert!(
        text.find("## Cadences").is_some_and(|at| at > text.find("## The engine as a listener").unwrap())
    );
}

#[test]
fn renders_the_phrase_endings_after_the_cadences() {
    let text = document();
    assert!(text.find("### Phrase endings").is_some_and(|at| at > text.find("## Cadences").unwrap()));
}

#[test]
fn notes_the_corrected_labels_under_the_test_table() {
    assert!(document().contains("**Corrected labels.**"));
}

#[test]
fn gives_the_figures_on_uncorrected_labels() {
    let table = "--no-corrections`.\n\n| collection | key | degree | quality | inversion | root | full |";
    assert!(document_with_comparisons().contains(table));
}

#[test]
fn compares_the_figures_with_the_chord_hypothesis_limit() {
    let row = "| all of tune | 40 | 50.0 | 50.0 | 50.0 | 50.0 | 50.0 (2.00) | 25.0 (3.00) | 90.0 (3.00) | 3.5 | 4.0 |";
    assert!(document_with_comparisons().contains(row));
}

#[test]
fn compares_the_figures_with_no_chord_hypothesis_limit() {
    assert!(document_with_comparisons().contains("| all of tune | none | 50.0 |"));
}

#[test]
fn says_the_chord_limit_cost_is_always_measured() {
    assert!(document().contains("`harmo results` always evaluates the sets a second time"));
}

#[test]
fn gives_augmentednet_figures_in_brackets() {
    assert!(document().contains("| WiR | 50.0 (81.8) | 50.0 (69.2) |"));
}

#[test]
fn lists_pieces_that_failed_to_load() {
    assert!(document().contains("`k311-2` (no main analysis)"));
}

#[test]
fn writes_agreement_rows_as_statements() {
    assert!(document().contains("| The two experts give the same label | 90.0 | 90.0 |"));
}

#[test]
fn gives_the_error_part_of_each_kind_of_key_difference() {
    assert!(document().contains("| parallel mode | 2 | 25.00 | 0.00 | 12.50 | 12.50 |"));
}

#[test]
fn ranks_error_kinds_with_their_share_and_pairs() {
    assert!(document().contains("| inversion | 25.0 | 2 | 50.0 | I6 vs I (2) |"));
}

#[test]
fn gives_the_share_of_frames_each_equivalence_credits() {
    assert!(document().contains(
        "| WiR (test) | 50.0 | 50.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 0.0 | 25.0 |"
    ));
}

#[test]
fn gives_the_share_of_the_analysts_disagreement_each_reported_equivalence_explains() {
    assert!(document().contains("| 20 | 10.0 | 25.0 | 0.0 |"));
}

#[test]
fn sets_the_engines_agreement_with_each_analyst_beside_the_analysts_own() {
    assert!(document().contains("| `agreement` | 100 | 90.0 | 80.0 | 70.0 | 15.0 | 85.0 |"));
}

#[test]
fn gives_each_kind_of_departure_with_its_ratio_its_interval_and_shared_share() {
    assert!(document().contains("| root: a third away | 20.00 | 5.00 | 4.0 | 3.0 to 5.0 | 10.0 |"));
}

#[test]
fn gives_the_gap_to_the_analysts_agreement_beside_the_target() {
    assert!(document().contains(
        "| Gap: how many points less often the engine agrees with one expert than the experts agree with each other | 15.0 |"
    ));
}

#[test]
fn states_the_departures_beyond_the_analysts_rates() {
    assert!(
        document().contains("5.0 points of the engine's 20.0 are within the experts' own rates and 15.0")
    );
}

#[test]
fn heads_the_agreement_table_with_the_column_that_counts_labels_written_differently() {
    assert!(document().contains("|  | key | chord | full | full or written differently |"));
}

#[test]
fn gives_coverage_by_layer() {
    assert!(document().contains("| chord | 25.0 | 3.00 |"));
}

#[test]
fn totals_the_disagreement_classes() {
    assert!(document().contains("| all | each class's | 4 | 50.0 | 25.0 |"));
}

#[test]
fn names_the_layer_each_disagreement_class_is_judged_on() {
    assert!(document().contains("| seventh vs triad | chord | 4 |"));
}

#[test]
fn counts_readings_cut_at_proposal_apart_from_those_never_held() {
    assert!(document().contains("| 0.0 | 3 | 0 |"));
}

#[test]
fn gives_distinct_keys_chords_and_chord_hypotheses_per_slice() {
    assert!(document().contains("| 3.0 | 2.5 | 2.0 | 1.5 | 4.0 |"));
}

#[test]
fn gives_the_length_of_wrong_spans_in_quarter_notes() {
    assert!(document().contains("| inversion | p | 4 | 0.2 | C: I6 | C: I |"));
}

#[test]
fn gives_how_soon_readings_are_offered() {
    assert!(document().contains("| agreement | 10 | 0.50 | 60.0 | 70.0 | 80.0 | 10.0 |"));
}

#[test]
fn gives_the_reading_at_the_time_where_the_experts_agree() {
    assert!(
        document()
            .contains("| Where they agree, the engine's reading at the time gives the same label | 80.0 |")
    );
}

#[test]
fn gives_the_quantiles_of_the_revision_window() {
    assert!(document().contains("| agreement | 3 | 2.4 | 3.0 | 4.0 | 5.0 | 5.6 | 6.0 |"));
}

#[test]
fn gives_changes_per_bar() {
    assert!(document().contains("| agreement | 4 | 0.25 | 0.50 | 0.25 | 0.25 | 1.50 | 1.75 | 1.25 |"));
}

#[test]
fn gives_readings_per_frame_and_their_match_rate_by_gap() {
    assert!(document().contains("| 0 | yes | 2.00 | 25.0 |"));
}

#[test]
fn marks_the_gaps_beyond_the_margin_as_not_offered() {
    assert!(document().contains("| 4–6 | no |"));
}

#[test]
fn gives_the_share_of_open_frames_and_the_key_right_when_open_and_settled() {
    assert!(document().contains("| agreement | 10 | 20.0 | 40.0 | 80.0 | 50.0 | 100.0 |"));
}

#[test]
fn gives_the_share_of_open_frames_where_the_analysts_keys_differ_and_agree() {
    assert!(document().contains("| agreement | 4 | 75.0 | 2 | 100.0 | 1 | 0.0 | 6 | 16.7 |"));
}

#[test]
fn places_the_key_status_after_the_changes_of_key_and_chord() {
    let text = document();
    let changes = text.find("### How often the key and the chord change").unwrap();
    assert!(text.find("### How often the key at the time is open").is_some_and(|at| at > changes));
}

#[test]
fn gives_the_share_of_spans_marked_at_each_margin() {
    assert!(document().contains("| agreement | 10 | 10.0 | 20.0 | 50.0 | 90.0 |"));
}

#[test]
fn divides_the_search_time_by_layer() {
    assert!(document().contains("| all of tune | 2 | 4.0 | 1.0 (25.0%) | 2.5 (62.5%) | 0.5 (12.5%) |"));
}

const COMPACT_TABLES: &str = "<summary>The same figures for the other sets with two analyses</summary>";

/// Returns the part of the document from the given header up to the next second-level header.
fn section(header: &str) -> String {
    let document = document();
    let start = document.find(header).expect("the section is written");
    let rest = &document[start + header.len()..];
    rest[..rest.find("\n## ").unwrap_or(rest.len())].to_string()
}

#[test]
fn gathers_tune_accuracy_among_the_figures_that_judge_a_change() {
    assert!(
        section("## Figures that judge a change")
            .contains("| Accuracy | the final reading matches the main expert's label exactly | 50.0 |")
    );
}

#[test]
fn gathers_the_unexplained_share_among_the_figures_that_judge_a_change() {
    assert!(
        section("## Figures that judge a change")
            .contains("| Nothing made unexplained | the final reading is unexplained | 25.0 |")
    );
}

#[test]
fn gathers_the_full_coverage_on_the_joint_list_among_the_figures_that_judge_a_change() {
    assert!(section("## Figures that judge a change").contains("| full | joint list | 90.0 | 3.00 |"));
}

#[test]
fn compares_the_test_split_with_augmentednet_in_the_overview() {
    assert!(section("## Overview").contains("the engine's is higher on 0 of them: all but WiR."));
}

#[test]
fn gives_how_often_the_experts_agree_in_the_overview() {
    assert!(section("## Overview").contains("the two give exactly the same label for 90.0% of the music"));
}

#[test]
fn divides_the_unexplained_share_between_key_and_chord_in_the_overview() {
    assert!(section("## Overview").contains("the chord alone is unexplained in 25.0% of the music"));
}

#[test]
fn gives_the_four_categories_of_the_final_reading_in_the_overview() {
    assert!(section("## Overview").contains(
        "right for 50.0% of the music, written differently for 25.0%, defensible for 0.0% and unexplained for 25.0%"
    ));
}

#[test]
fn gives_the_three_readings_of_each_set() {
    assert!(document().contains("| tune | best of the 1.00 readings offered | 100.0 | 0.0 | 0.0 | 0.0 |"));
}

#[test]
fn names_each_collection_once_with_its_pieces() {
    assert!(document().contains(
        "| WiR (1 piece) | final reading | 50.0 | 25.0 | 0.0 | 25.0 |\n|  | reading at the time |"
    ));
}

#[test]
fn sorts_the_key_on_its_own() {
    assert!(document().contains("| tune | 75.0 | 0.0 | 0.0 | 25.0 |"));
}

#[test]
fn keeps_exact_match_only_in_the_comparison_with_published_systems() {
    let text = document();
    let comparison = text.find("## For comparison with published systems").unwrap();
    assert!(text.find("| collection | key | degree |").is_some_and(|at| at > comparison));
    assert!(!text.contains("full eq") && !text.contains("key eq"));
}

#[test]
fn gives_the_run_after_the_details() {
    let text = document();
    assert!(text.find("## About this run").is_some_and(|at| at > text.find("## Details").unwrap()));
}

#[test]
fn collapses_the_figures_of_agreement_tune() {
    assert!(document().contains("<summary>The same figures for <code>agreement-tune</code></summary>"));
}

#[test]
fn gives_the_target_beside_the_final_reading_in_the_compact_agreement_table() {
    let row =
        "| Where they agree, the final reading gives the same label (target) | 90.0 (90.0) | 90.0 (90.0) |";
    assert!(section(COMPACT_TABLES).contains(row));
}

#[test]
fn takes_keys_and_chords_by_layer_and_numerals_from_the_joint_list_in_the_compact_table() {
    let row = "| Where they disagree, the engine offers both of their readings | 50.0 | 25.0 | 90.0 | 90.0 |";
    assert!(section(COMPACT_TABLES).contains(row));
}

#[test]
fn gives_the_mean_offered_in_each_list_in_the_compact_table() {
    let row = "| Readings offered per frame, on average | 2.00 | 3.00 | 3.00 |  |";
    assert!(section(COMPACT_TABLES).contains(row));
}

#[test]
fn gives_the_full_agreement_tables_only_to_the_sets_with_two_analyses_throughout() {
    assert!(
        !section(COMPACT_TABLES)
            .contains("Where they agree, the engine's final reading gives the same label")
    );
}

#[test]
fn collapses_the_search_time_with_a_blank_line_after_its_title() {
    assert!(section("## Details").contains("<summary>Search time by layer</summary>\n\nThe CPU seconds"));
}

#[test]
fn collapses_the_cost_of_the_chord_hypothesis_limit() {
    let block = "<summary>What the limit on chord hypotheses costs</summary>\n\nAfter each slice";
    assert!(section("## Details").contains(block));
}

#[test]
fn collapses_the_revision_window_of_each_corpus() {
    assert!(section("## Details").contains("<summary>The revision window, by corpus</summary>"));
}

#[test]
fn gives_the_frames_corrected_or_made_wrong_later() {
    assert!(document().contains("| exact | 62.5 | 12.5 | 12.5 | 12.5 |"));
}

#[test]
fn gives_the_frames_made_wrong_later_by_how_the_final_reading_differs() {
    assert!(document().contains("| right key, only the inversion differs | 12.50 |"));
}
