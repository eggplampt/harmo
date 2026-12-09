//! A set's diagnosis of the readings offered, as `diagnose --json` writes it by default.

use super::alternative_kinds::AlternativeTally;
use super::best_offered::BestOfferedTally;
use super::summary::SetDiagnosis;
use serde::Serialize;

#[derive(Serialize)]
pub struct OfferedSetDiagnosis<'a> {
    pub name: &'a str,
    pub pieces: usize,
    /// The best of the readings offered at each frame, and the error kinds where none is acceptable.
    pub best_offered: &'a BestOfferedTally,
    /// The alternatives offered, by how each differs from the first reading.
    pub alternatives: &'a AlternativeTally,
}

impl<'a> OfferedSetDiagnosis<'a> {
    pub fn of(set: &'a SetDiagnosis) -> OfferedSetDiagnosis<'a> {
        OfferedSetDiagnosis {
            name: &set.name,
            pieces: set.pieces,
            best_offered: &set.best_offered,
            alternatives: &set.alternatives,
        }
    }
}
