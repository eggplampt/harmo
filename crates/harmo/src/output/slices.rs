//! The slices of the analysis document: when each slice index used elsewhere in the document sounds.

use crate::score::model::Score;
use crate::score::slicing::Slice;
use serde::Serialize;

/// When a slice sounds, in quarter notes from the start of the piece, and the measure it begins in.
#[derive(Serialize)]
pub struct SliceOutput {
    pub start: f64,
    pub end: f64,
    pub measure: String,
}

/// Describes every slice, in order, so that a slice index is a position in the list.
pub fn slices_output(score: &Score, slices: &[Slice]) -> Vec<SliceOutput> {
    let slice_output = |slice: &Slice| SliceOutput {
        start: slice.start,
        end: slice.start + slice.duration,
        measure: score.measures[slice.measure].number.clone(),
    };
    slices.iter().map(slice_output).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::score::musicxml::read_score;
    use crate::score::slicing::slice_score;
    use std::path::Path;

    fn cadence_slices() -> Vec<SliceOutput> {
        let score = read_score(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/cadence.musicxml"
        )))
        .unwrap();
        slices_output(&score, &slice_score(&score))
    }

    #[test]
    fn each_slice_ends_where_the_next_begins() {
        assert!(cadence_slices().windows(2).all(|pair| pair[0].end == pair[1].start));
    }

    #[test]
    fn a_slice_names_the_measure_it_begins_in() {
        assert_eq!(cadence_slices().last().unwrap().measure, "4");
    }
}
