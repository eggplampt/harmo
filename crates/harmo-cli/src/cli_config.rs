//! The settings of the search, the offers and the judging that the commands read from the command line.

use crate::cli_args::Args;
use harmo::engine::chord_hooks::RivalKind;
use harmo::engine::search::Config;
use harmo::offers::config::OfferConfig;
use harmo_bench::bench::equivalence::{Credit, Equivalences};
use harmo_bench::bench::runner::{BenchPiece, EvalConfig};

/// Reads the engine, offer and judging settings that `bench` and the commands that search a score take.
pub fn eval_config(args: &Args) -> Result<EvalConfig, String> {
    if args.has("detail") && args.positional(0).is_some_and(|value| value.parse::<f64>().is_ok()) {
        return Err("--detail takes no value".into());
    }
    let defaults = EvalConfig::default();
    let number = |name: &str, default: f64| args.number(name).map(|n| n.unwrap_or(default));
    let offer_margin = number("offer-margin", defaults.offers.offer_margin as f64)?;
    let offers = OfferConfig {
        engine: Config {
            beam_width: number("beam", defaults.offers.engine.beam_width as f64)? as usize,
            beam_margin: number("beam-margin", defaults.offers.engine.beam_margin as f64)? as f32,
            each_key: number("each-key", defaults.offers.engine.each_key as u8 as f64)? != 0.0,
            hearings_per_key: number("hearings-per-key", defaults.offers.engine.hearings_per_key as f64)?
                as usize,
            chord_hypothesis_width: number(
                "chord-hypotheses",
                defaults.offers.engine.chord_hypothesis_width as f64,
            )? as usize,
            candidate_limit: number("candidates", defaults.offers.engine.candidate_limit as f64)? as usize,
            record_pruning: false,
            chord_parents: number("chord-parents", defaults.offers.engine.chord_parents as f64)? as usize,
            chord_parent_kind: match number(
                "chord-parent-detail",
                is_detail(defaults.offers.engine.chord_parent_kind),
            )? {
                0.0 => RivalKind::Reading,
                _ => RivalKind::Detail,
            },
            history_parents: number("history-parents", defaults.offers.engine.history_parents as f64)?
                as usize,
            history_window: number("history-window", defaults.offers.engine.history_window)?,
            history_function: number(
                "history-function",
                defaults.offers.engine.history_function as u8 as f64,
            )? != 0.0,
            history_parent_kind: match number(
                "history-parent-detail",
                is_detail(defaults.offers.engine.history_parent_kind),
            )? {
                0.0 => RivalKind::Reading,
                _ => RivalKind::Detail,
            },
            history_parent_margin: number("history-parent-margin", 0.0)? as f32,
            hearing_parent_margin: number(
                "hearing-parent-margin",
                defaults.offers.engine.hearing_parent_margin as f64,
            )? as f32,
            merged_margin: number("merged-margin", defaults.offers.engine.merged_margin as f64)? as f32,
            merged_kin: match number("merged-kin", -1.0)? {
                k if k < -1.5 => None,
                k if k < 0.0 => defaults.offers.engine.merged_kin,
                k => Some(k as u8),
            },
            seventh_parent_margin: number(
                "seventh-parent-margin",
                defaults.offers.engine.seventh_parent_margin as f64,
            )? as f32,
            seventh_parent_kind: match number(
                "seventh-parent-detail",
                is_detail(defaults.offers.engine.seventh_parent_kind),
            )? {
                0.0 => RivalKind::Reading,
                _ => RivalKind::Detail,
            },
            seventh_parent_omits: number(
                "seventh-parent-omits",
                f64::from(defaults.offers.engine.seventh_parent_omits),
            )? as u8,
            near_copies: number("near-copies", 0.0)? != 0.0,
            plausible_key_margin: number("plausible-key-margin", 0.0)? as f32,
            plausible_chord_margin: number("plausible-chord-margin", 0.0)? as f32,
            deferred_charge: harmo::engine::deferred_charge::DeferredCharge {
                horizon: number("defer-change", 0.0)?,
                departures: args.has("defer-departures"),
            },
            ..defaults.offers.engine
        },
        offer_count: number("offer-count", defaults.offers.offer_count as f64)? as usize,
        offer_margin: offer_margin as f32,
        offer_lag: number("offer-lag", defaults.offers.offer_lag)?,
        settled_lag: number("settled-lag", defaults.offers.settled_lag)?,
        key_offer_margin: number("key-offer-margin", defaults.offers.key_offer_margin as f64)? as f32,
        chord_offer_margin: number("chord-offer-margin", defaults.offers.chord_offer_margin as f64)? as f32,
        numeral_offer_margin: number("numeral-offer-margin", defaults.offers.numeral_offer_margin as f64)?
            as f32,
        interpretive_margin: number("interpretive-margin", defaults.offers.interpretive_margin as f64)?
            as f32,
        offer_rules: number("offer-rules", defaults.offers.offer_rules as f64)? as u8,
        merged_offers: match number("merged-offers", -1.0)? {
            n if n < -1.5 => None,
            n if n < 0.0 => defaults.offers.merged_offers,
            n => Some(n as usize),
        },
        ..defaults.offers.clone()
    };
    Ok(EvalConfig {
        offers,
        timing_tolerance: number("timing-tolerance", defaults.timing_tolerance)?,
        detail_limit: number("detail-limit", defaults.detail_limit)?,
        pivot_limit: number("pivot-limit", defaults.pivot_limit)?,
        equivalences: equivalences(args)?,
        measure_offer_delays: args.has("offer-delays"),
        measure_calibration: args.has("calibration"),
        measure_cadences: args.has("cadences"),
        before_piece: Some(install_probes),
    })
}

/// Gives the probe rules that the command line adds, if any, the expert labels of a piece about to be analyzed.
fn install_probes(piece: &BenchPiece) {
    harmo_probes::oracle::install(piece);
    harmo_probes::expert_context::install(piece);
}

/// Returns every equivalence except those named by `--without-equivalence`.
pub fn equivalences(args: &Args) -> Result<Equivalences, String> {
    let without = |set: Equivalences, name: &String| {
        let credit =
            Credit::named(name).ok_or(format!("--without-equivalence: no equivalence named {name}"))?;
        Ok(set.without(credit))
    };
    args.values("without-equivalence").iter().try_fold(Equivalences::ALL, without)
}

/// Returns 1 for the `Detail` kind and 0 for the `Reading` kind, as the command line and runs give it.
pub fn is_detail(kind: RivalKind) -> f64 {
    (kind == RivalKind::Detail) as u8 as f64
}
