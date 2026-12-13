//! Scores how well the notes of a slice fit the chord of a reading: the members that account for them
//! (`compatibility`) and the cost of the notes the chord leaves out (`dissonance`).

pub mod compatibility;
pub mod dissonance;
mod pedal;

use crate::engine::rule::Rule;

pub use compatibility::assess_compatibility;
pub use dissonance::{assess_dissonance, contradiction};

pub const RULES: &[Rule] = &[compatibility::RULE, dissonance::RULE];
