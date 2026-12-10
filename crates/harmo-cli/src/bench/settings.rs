//! The settings saved with a bench run, by which two runs are told comparable or not.

use crate::config::is_detail;
use harmo_bench::equivalence::{Credit, EQUIVALENCES};
use harmo_bench::runner::EvalConfig;

pub fn settings_of(config: &EvalConfig) -> std::collections::BTreeMap<String, f64> {
    [
        ("beam", config.offers.engine.beam_width as f64),
        ("beam_margin", config.offers.engine.beam_margin as f64),
        ("each_key", config.offers.engine.each_key as u8 as f64),
        ("hearings_per_key", config.offers.engine.hearings_per_key as f64),
        ("chord_hypotheses", config.offers.engine.chord_hypothesis_width as f64),
        ("candidates", config.offers.engine.candidate_limit as f64),
        ("chord_parents", config.offers.engine.chord_parents as f64),
        ("chord_parent_detail", is_detail(config.offers.engine.chord_parent_kind)),
        ("history_parents", config.offers.engine.history_parents as f64),
        ("history_window", config.offers.engine.history_window),
        ("history_parent_detail", is_detail(config.offers.engine.history_parent_kind)),
        ("history_parent_margin", config.offers.engine.history_parent_margin as f64),
        ("hearing_parent_margin", config.offers.engine.hearing_parent_margin as f64),
        ("merged_margin", config.offers.engine.merged_margin as f64),
        ("merged_kin", config.offers.engine.merged_kin.map_or(-1.0, f64::from)),
        ("merged_offers", config.offers.merged_offers.map_or(-1.0, |n| n as f64)),
        ("offer_rules", config.offers.offer_rules as f64),
        ("near_copies", config.offers.engine.near_copies as u8 as f64),
        ("plausible_key_margin", config.offers.engine.plausible_key_margin as f64),
        ("plausible_chord_margin", config.offers.engine.plausible_chord_margin as f64),
        ("offer_count", config.offers.offer_count as f64),
        ("offer_margin", config.offers.offer_margin as f64),
        ("offer_lag", config.offers.offer_lag),
        ("settled_lag", config.offers.settled_lag),
        ("key_offer_margin", config.offers.key_offer_margin as f64),
        ("chord_offer_margin", config.offers.chord_offer_margin as f64),
        ("numeral_offer_margin", config.offers.numeral_offer_margin as f64),
        ("interpretive_margin", config.offers.interpretive_margin as f64),
        ("timing_tolerance", config.timing_tolerance),
        ("detail_limit", config.detail_limit),
        ("pivot_limit", config.pivot_limit),
        ("defer_change", config.offers.engine.deferred_charge.horizon),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .chain(without_equivalences(config))
    .collect()
}

/// Names the equivalences switched off, as settings with the value 1.
fn without_equivalences(config: &EvalConfig) -> impl Iterator<Item = (String, f64)> + '_ {
    let is_off = |e: &Credit| !config.equivalences.contains(*e);
    EQUIVALENCES.into_iter().filter(is_off).map(|e| (format!("without_equivalence_{}", e.name()), 1.0))
}
