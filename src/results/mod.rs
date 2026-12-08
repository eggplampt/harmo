//! Writes RESULTS.md: every figure that `bench` and `diagnose` compute for the standard sets,
//! with notes on how to read them.

pub mod comparison_runs;
pub mod judged;
pub mod markdown;
mod markdown_accuracy;
mod markdown_accuracy_further;
mod markdown_agreement;
mod markdown_agreement_compact;
mod markdown_blocks;
mod markdown_cadences;
mod markdown_calibration;
mod markdown_chord_limit;
mod markdown_closure;
mod markdown_corrections;
mod markdown_details;
mod markdown_disagreements;
mod markdown_equivalents;
mod markdown_errors;
mod markdown_errors_examples;
mod markdown_flows;
mod markdown_header;
mod markdown_key_split;
mod markdown_key_status;
mod markdown_kinds;
mod markdown_listener;
mod markdown_offer_delays;
mod markdown_overview;
mod markdown_peer;
mod markdown_phrases;
mod markdown_practical;
mod markdown_practice;
mod markdown_runtime;
mod markdown_set_figures;
mod markdown_summary;
mod markdown_surface;
mod markdown_table;
#[cfg(test)]
mod markdown_tests;
pub mod record;
mod set_names;
pub mod set_runtime;
