//! The engine core and its interface to rules.

pub mod bass;
pub mod candidate_cut;
pub mod chord;
pub mod continuations;
pub mod deferred_charge;
pub mod exits;
pub mod finding;
pub mod hearing_parents;
pub mod history;
pub mod hypothesis;
pub mod key;
pub mod layer_history;
pub mod layers;
pub mod merged;
pub mod model;
pub mod moment;
pub mod near_copies;
pub mod parents;
pub mod path;
pub mod pending;
pub mod proposals;
pub mod provisional;
pub mod pruning;
pub mod rank_history;
pub mod ranking;
pub mod rule;
pub mod ruleset;
pub mod search;
pub mod segment_extension;
mod seventh_parents;
#[cfg(any(test, feature = "test-support"))]
pub mod test_layers;
pub mod trace;
