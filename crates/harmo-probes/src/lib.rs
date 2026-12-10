//! Research probes: one-off measures and rules that read the expert labels, used to find out why the engine
//! reads a place as it does. None of them is part of the benchmark.

pub mod expert_context;
mod expert_context_facts;
pub mod fit_totals;
pub mod memory_facts;
pub mod oracle;
pub mod oracle_boundary;
pub mod oracle_role;
pub mod probe_added_keys;
pub mod probe_both_chords;
pub mod probe_both_keys;
pub mod probe_cadences;
pub mod probe_layer_offers;
pub mod probe_lone;
pub mod probe_lost;
pub mod probe_lost_causes;
pub mod probe_lost_facts;
pub mod probe_ranked_low;
pub mod probe_ranked_low_contrast;
pub mod probe_recovery;
