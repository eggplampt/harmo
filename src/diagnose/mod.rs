//! Breaks the engine's errors on a benchmark set down by kind, to show where it loses the most.
//!
//! Every frame that the top reading gets wrong is assigned exactly one error kind.
//! Frames where a piece's analysts disagree are set apart
//! and classified by what the analysts differ on.

pub mod area_evidence;
pub mod area_evidence_checks;
pub mod area_evidence_report;
pub mod area_features;
pub mod area_passages;
pub mod bass_change_sites;
pub mod beam_absence;
pub mod beam_diversity;
pub mod chord_relation;
pub mod class_layer;
pub mod descent;
pub mod disagreement_class;
pub mod dominant_probe;
pub mod error_kind;
pub mod flow_shape;
pub mod flows;
pub mod frame_runs;
pub mod gap_trajectory;
pub mod key_areas;
pub mod key_dependence;
pub mod key_onset;
pub mod key_relation;
pub mod key_survival;
pub mod key_timing;
pub mod key_timing_boundary;
pub mod key_timing_class;
pub mod key_timing_peer;
pub mod key_timing_report;
pub mod label_runs_probe;
pub mod layer_producibility;
pub mod layer_rank;
pub mod missed_chord;
pub mod missed_chord_beam;
pub mod missed_chord_counts;
pub mod missed_chord_onset;
pub mod missed_chord_tally;
pub mod missing_reading;
pub mod monophony;
pub mod piece_context;
pub mod piece_disagreements;
pub mod piece_errors;
pub mod producibility;
pub mod report_text;
pub mod report_text_detail;
pub mod report_text_disagreements;
pub mod report_text_flows;
pub mod report_text_missed;
pub mod report_text_missed_meter;
pub mod report_text_surface;
pub mod spans;
pub mod splice;
pub mod splice_probe;
pub mod splice_report;
pub mod splice_search;
pub mod spoil_final;
pub mod spoil_flip;
pub mod spoil_probe;
pub mod spoil_traces;
pub mod summary;
pub mod surface_tally;
pub mod tally;
pub mod tally_class;
