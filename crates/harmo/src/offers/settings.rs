//! The settings of the search and of what it offers, by name: the one list from which the command line reads them,
//! runs record them and sweeps vary them. What each setting does is documented on its field.

use super::config::OfferConfig;
use crate::engine::chord::hooks::RivalKind;
use crate::engine::setting::Setting;

/// Every setting of the search and of the offers, in the order runs list them.
pub const SETTINGS: &[Setting<OfferConfig>] = &[
    Setting {
        name: "beam",
        get: |c| c.engine.beam_width as f64,
        set: |c, v| c.engine.beam_width = v as usize,
    },
    Setting {
        name: "beam_margin",
        get: |c| f64::from(c.engine.beam_margin),
        set: |c, v| c.engine.beam_margin = v as f32,
    },
    Setting {
        name: "each_key",
        get: |c| switch(c.engine.each_key),
        set: |c, v| c.engine.each_key = v != 0.0,
    },
    Setting {
        name: "hearings_per_key",
        get: |c| c.engine.hearings_per_key as f64,
        set: |c, v| c.engine.hearings_per_key = v as usize,
    },
    Setting {
        name: "chord_hypotheses",
        get: |c| c.engine.chord_hypothesis_width as f64,
        set: |c, v| c.engine.chord_hypothesis_width = v as usize,
    },
    Setting {
        name: "candidates",
        get: |c| c.engine.candidate_limit as f64,
        set: |c, v| c.engine.candidate_limit = v as usize,
    },
    Setting {
        name: "chord_parents",
        get: |c| c.engine.chord_parents as f64,
        set: |c, v| c.engine.chord_parents = v as usize,
    },
    Setting {
        name: "chord_parent_detail",
        get: |c| is_detail(c.engine.chord_parent_kind),
        set: |c, v| c.engine.chord_parent_kind = RivalKind::from_param(v),
    },
    Setting {
        name: "history_parents",
        get: |c| c.engine.history_parents as f64,
        set: |c, v| c.engine.history_parents = v as usize,
    },
    Setting {
        name: "history_window",
        get: |c| c.engine.history_window,
        set: |c, v| c.engine.history_window = v,
    },
    Setting {
        name: "history_function",
        get: |c| switch(c.engine.history_function),
        set: |c, v| c.engine.history_function = v != 0.0,
    },
    Setting {
        name: "history_parent_detail",
        get: |c| is_detail(c.engine.history_parent_kind),
        set: |c, v| c.engine.history_parent_kind = RivalKind::from_param(v),
    },
    Setting {
        name: "history_parent_margin",
        get: |c| f64::from(c.engine.history_parent_margin),
        set: |c, v| c.engine.history_parent_margin = v as f32,
    },
    Setting {
        name: "hearing_parent_margin",
        get: |c| f64::from(c.engine.hearing_parent_margin),
        set: |c, v| c.engine.hearing_parent_margin = v as f32,
    },
    Setting {
        name: "merged_margin",
        get: |c| f64::from(c.engine.merged_margin),
        set: |c, v| c.engine.merged_margin = v as f32,
    },
    // A negative value leaves the setting unset.
    Setting {
        name: "merged_kin",
        get: |c| c.engine.merged_kin.map_or(-1.0, f64::from),
        set: |c, v| c.engine.merged_kin = (v >= 0.0).then_some(v as u8),
    },
    Setting {
        name: "seventh_parent_margin",
        get: |c| f64::from(c.engine.seventh_parent_margin),
        set: |c, v| c.engine.seventh_parent_margin = v as f32,
    },
    Setting {
        name: "seventh_parent_detail",
        get: |c| is_detail(c.engine.seventh_parent_kind),
        set: |c, v| c.engine.seventh_parent_kind = RivalKind::from_param(v),
    },
    Setting {
        name: "seventh_parent_omits",
        get: |c| f64::from(c.engine.seventh_parent_omits),
        set: |c, v| c.engine.seventh_parent_omits = v as u8,
    },
    Setting {
        name: "near_copies",
        get: |c| switch(c.engine.near_copies),
        set: |c, v| c.engine.near_copies = v != 0.0,
    },
    Setting {
        name: "plausible_key_margin",
        get: |c| f64::from(c.engine.plausible_key_margin),
        set: |c, v| c.engine.plausible_key_margin = v as f32,
    },
    Setting {
        name: "plausible_chord_margin",
        get: |c| f64::from(c.engine.plausible_chord_margin),
        set: |c, v| c.engine.plausible_chord_margin = v as f32,
    },
    Setting {
        name: "defer_change",
        get: |c| c.engine.deferred_charge.horizon,
        set: |c, v| c.engine.deferred_charge.horizon = v,
    },
    Setting {
        name: "defer_departures",
        get: |c| switch(c.engine.deferred_charge.departures),
        set: |c, v| c.engine.deferred_charge.departures = v != 0.0,
    },
    Setting { name: "offer_count", get: |c| c.offer_count as f64, set: |c, v| c.offer_count = v as usize },
    Setting {
        name: "offer_margin",
        get: |c| f64::from(c.offer_margin),
        set: |c, v| c.offer_margin = v as f32,
    },
    Setting { name: "offer_lag", get: |c| c.offer_lag, set: |c, v| c.offer_lag = v },
    Setting { name: "settled_lag", get: |c| c.settled_lag, set: |c, v| c.settled_lag = v },
    Setting {
        name: "key_offer_margin",
        get: |c| f64::from(c.key_offer_margin),
        set: |c, v| c.key_offer_margin = v as f32,
    },
    Setting {
        name: "chord_offer_margin",
        get: |c| f64::from(c.chord_offer_margin),
        set: |c, v| c.chord_offer_margin = v as f32,
    },
    Setting {
        name: "numeral_offer_margin",
        get: |c| f64::from(c.numeral_offer_margin),
        set: |c, v| c.numeral_offer_margin = v as f32,
    },
    Setting {
        name: "interpretive_margin",
        get: |c| f64::from(c.interpretive_margin),
        set: |c, v| c.interpretive_margin = v as f32,
    },
    Setting { name: "offer_rules", get: |c| f64::from(c.offer_rules), set: |c, v| c.offer_rules = v as u16 },
    // A negative value leaves the setting unset.
    Setting {
        name: "merged_offers",
        get: |c| c.merged_offers.map_or(-1.0, |n| n as f64),
        set: |c, v| c.merged_offers = (v >= 0.0).then_some(v as usize),
    },
];

/// Returns the setting that `name` names, if any.
pub fn setting_named(name: &str) -> Option<&'static Setting<OfferConfig>> {
    SETTINGS.iter().find(|setting| setting.name == name)
}

fn switch(on: bool) -> f64 {
    f64::from(u8::from(on))
}

/// Returns 1 for the `Detail` kind and 0 for the `Reading` kind, as `RivalKind::from_param` reads them.
fn is_detail(kind: RivalKind) -> f64 {
    switch(kind == RivalKind::Detail)
}
