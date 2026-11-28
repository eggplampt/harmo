//! The evaluations that the results document sets beside the main one.

use super::record::Evaluation;
use super::set_runtime::set_runtimes;
use crate::bench::report;
use crate::bench::runner::{BenchPiece, EvalConfig, evaluate};
use crate::engine::ruleset::RuleSet;
use crate::engine::search::Config;

/// The sets whose search time the results document gives.
pub const RUNTIME_SETS: [&str; 4] = ["anet-test", "tune", "agreement", "agreement-tune"];

/// Evaluates the pieces with the given settings, summarizing the named sets.
/// Offer delays and hindsight are not measured.
pub fn evaluate_sets(
    pieces: &[BenchPiece],
    rules: &RuleSet,
    config: &EvalConfig,
    sets: &[String],
) -> Evaluation {
    let config = EvalConfig { measure_offer_delays: false, measure_hindsight: false, ..config.clone() };
    let results = evaluate(pieces, rules, &config);
    Evaluation { accuracy: report::summarize(&results, sets), runtime: set_runtimes(&results, &RUNTIME_SETS) }
}

/// Returns the settings with no limit on the chord hypotheses kept.
pub fn without_chord_limit(config: &EvalConfig) -> EvalConfig {
    EvalConfig { engine: Config { chord_hypothesis_width: 0, ..config.engine.clone() }, ..config.clone() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_only_the_chord_hypothesis_limit() {
        let config = without_chord_limit(&EvalConfig::default());
        let engine = &config.engine;
        assert_eq!((engine.chord_hypothesis_width, engine.beam_width), (0, Config::default().beam_width));
    }
}
