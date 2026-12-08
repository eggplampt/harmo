//! Blind review: a sheet of readings for a teacher to accept or reject without knowing their source.
//!
//! Agreement with an expert's label cannot tell a defensible reading from an error,
//! and no test of a single reading against the notes could be validated (see
//! docs/design/defensible-readings.md). A judge can, if the judge is checked:
//! the sheet mixes the engine's readings with experts' own readings, which should be accepted,
//! and with labels moved from another bar, which should be rejected.

pub mod candidates;
pub mod sample;
pub mod score;
pub mod sheet;
