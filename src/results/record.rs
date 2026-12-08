//! The data behind a results document: the run's circumstances and the summaries it produced.

use super::judged::JudgedEstimate;
use super::set_runtime::SetRuntime;
use crate::bench::cadence_summary::CadenceGroup;
use crate::bench::closure_intervals::ClosureTable;
use crate::bench::phrase_summary::PhraseGroup;
use crate::bench::report::SetRecord;
use crate::diagnose::summary::SetDiagnosis;
use std::collections::BTreeMap;

pub struct ResultsRecord {
    pub header: RunHeader,
    /// Accuracy and expert agreement for each evaluated set.
    pub accuracy: Vec<SetRecord>,
    /// The search time of the main sets, by layer.
    pub runtime: Vec<SetRuntime>,
    /// The error diagnosis for each diagnosed set.
    pub diagnoses: Vec<SetDiagnosis>,
    /// The evaluation with no limit on the chord hypotheses kept.
    pub unlimited: Evaluation,
    /// The evaluation of the test split on its labels as published, without corrections, when it was run.
    pub uncorrected: Option<Evaluation>,
    /// The cadences detected in the main evaluation, compared with the labels, by corpus.
    pub cadences: Vec<CadenceGroup>,
    /// The phrase endings placed in the main evaluation, compared with the labels, by corpus.
    pub phrases: Vec<PhraseGroup>,
    /// Precision, recall and F1 of cadences and phrase endings by split and corpus, with intervals.
    pub closure: Vec<ClosureTable>,
    /// The judges' estimate of how much of the music is wrong, where it has been made.
    pub judged: Option<JudgedEstimate>,
}

/// The figures of an evaluation run beside the main one, with other settings or data.
pub struct Evaluation {
    pub accuracy: Vec<SetRecord>,
    pub runtime: Vec<SetRuntime>,
}

/// What was run, when, and how long it took.
pub struct RunHeader {
    /// The short commit hash.
    pub commit: String,
    /// Whether the engine's source differs from the commit.
    pub has_uncommitted_changes: bool,
    pub date: String,
    pub settings: BTreeMap<String, f64>,
    /// The weights and parameters files, if the defaults were overridden.
    pub weights: Option<String>,
    pub pieces: usize,
    /// Pieces that could not be loaded, with the reason.
    pub failures: Vec<(String, String)>,
    pub threads: usize,
    pub bench_seconds: f64,
    pub diagnose_seconds: f64,
    /// The evaluations run beside the main one.
    pub comparison_seconds: f64,
    pub total_seconds: f64,
}
