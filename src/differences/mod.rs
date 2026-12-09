//! Breaks the engine's errors on a benchmark set down by kind, to show where it loses the most.
//!
//! Every frame that the reading ranked first at the end gets wrong is assigned exactly one error kind.
//! Frames where a piece's analysts disagree are set apart
//! and classified by what the analysts differ on.

pub mod alternative_kinds;
pub mod alternatives_run;
pub mod bass_change_sites;
pub mod beam_absence;
pub mod beam_diversity;
pub mod best_offered;
pub mod chord_relation;
pub mod class_layer;
pub mod descent;
pub mod disagreement_class;
pub mod error_kind;
pub mod flow_shape;
pub mod flows;
pub mod frame_runs;
pub mod gap_trajectory;
pub mod key_areas;
pub mod key_dependence;
pub mod key_footing;
pub mod key_onset;
pub mod key_relation;
pub mod key_split;
pub mod key_split_tally;
pub mod key_survival;
pub mod layer_producibility;
pub mod layer_rank;
pub mod line_tally;
pub mod line_texture;
pub mod missed_chord;
pub mod missed_chord_beam;
pub mod missed_chord_counts;
pub mod missed_chord_onset;
pub mod missed_chord_tally;
pub mod missing_reading;
pub mod offered_summary;
pub mod piece_context;
pub mod piece_disagreements;
pub mod piece_errors;
pub mod producibility;
pub mod report_text;
pub mod report_text_alternatives;
pub mod report_text_detail;
pub mod report_text_disagreements;
pub mod report_text_flows;
pub mod report_text_key_split;
pub mod report_text_lines;
pub mod report_text_missed;
pub mod report_text_missed_meter;
pub mod report_text_offered;
pub mod report_text_surface;
pub mod settled_offers;
pub mod spans;
pub mod summary;
pub mod surface_tally;
pub mod tally;
pub mod tally_class;
