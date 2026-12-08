//! The summaries of a run that RESULTS.md is written from.

use super::judged::JudgedEstimate;
use crate::bench::closure_intervals::ClosureTable;
use crate::bench::report::SetRecord;
use crate::diagnose::summary::SetDiagnosis;

pub struct ResultsRecord {
    /// Accuracy and expert agreement for each evaluated set.
    pub accuracy: Vec<SetRecord>,
    /// The error diagnosis for each diagnosed set.
    pub diagnoses: Vec<SetDiagnosis>,
    /// Precision, recall and F1 of cadences and phrase endings by split and corpus, with intervals.
    pub closure: Vec<ClosureTable>,
    /// The judges' estimate of how much of the music is wrong, where it has been made.
    pub judged: Option<JudgedEstimate>,
}
