//! Rules-based, multi-interpretation harmonic analysis of MusicXML scores.

pub mod bench;
pub mod cadence;
pub mod cli_analyze;
pub mod cli_analyze_cadences;
pub mod cli_analyze_key_changes;
pub mod cli_analyze_key_status;
pub mod cli_analyze_phrases;
pub mod cli_args;
pub mod cli_inspect;
pub mod cli_labelfit;
pub mod cli_overrides;
pub mod cli_review;
pub mod cli_view;
pub mod diagnose;
pub mod engine;
pub mod labelfit;
pub mod modulation;
pub mod output;
pub mod phrase;
pub mod pitch;
pub mod results;
pub mod review;
pub mod rules;
pub mod score;
pub mod theory;
pub mod view;
