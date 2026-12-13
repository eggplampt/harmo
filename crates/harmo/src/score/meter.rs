//! Metric strength of positions within a measure.

use super::model::{Measure, Offset};

const EPSILON: f64 = 1e-6;

/// The metric level of a downbeat.
pub const DOWNBEAT: u8 = 4;
/// The metric level of the middle of a measure with an even number of beats, four or more.
pub const HALF_BAR: u8 = 3;
/// The metric level of any other beat. A position is on a beat where its level is at least this.
pub const BEAT: u8 = 2;
/// The metric level of a subdivision of the beat.
pub const SUBDIVISION: u8 = 1;

/// The metric level of a position: `DOWNBEAT`, `HALF_BAR`, `BEAT`, `SUBDIVISION`, or 0 for anything weaker.
pub fn metric_level(measure: &Measure, offset_in_measure: Offset) -> u8 {
    let position = effective_position(measure, offset_in_measure);
    let (beat, beats) = beat_unit(measure);
    let subdivision = if is_compound(measure) { beat / 3.0 } else { beat / 2.0 };
    if is_multiple(position, measure.nominal_duration()) {
        DOWNBEAT
    } else if beats % 2 == 0 && beats > 2 && is_multiple(position, measure.nominal_duration() / 2.0) {
        HALF_BAR
    } else if is_multiple(position, beat) {
        BEAT
    } else if is_multiple(position, subdivision) {
        SUBDIVISION
    } else {
        0
    }
}

/// Measures positions in a pickup measure from the end, as if the measure were complete.
fn effective_position(measure: &Measure, offset_in_measure: Offset) -> Offset {
    let shortfall = measure.nominal_duration() - measure.duration;
    if shortfall > EPSILON { offset_in_measure + shortfall } else { offset_in_measure }
}

fn is_compound(measure: &Measure) -> bool {
    measure.beat_type >= 8 && measure.beats.is_multiple_of(3) && measure.beats > 3
}

/// Returns the length of the measure's beat in quarter notes: a dotted quarter in 6/8, for example.
pub fn beat_length(measure: &Measure) -> Offset {
    beat_unit(measure).0
}

/// Returns the beat length in quarter notes and the number of beats per measure.
fn beat_unit(measure: &Measure) -> (Offset, u32) {
    let unit = 4.0 / measure.beat_type as f64;
    if is_compound(measure) { (unit * 3.0, measure.beats / 3) } else { (unit, measure.beats) }
}

fn is_multiple(position: Offset, unit: Offset) -> bool {
    let ratio = position / unit;
    (ratio - ratio.round()).abs() < EPSILON
}
