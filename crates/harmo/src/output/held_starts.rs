//! The held starts of the analysis document: the places where the reading held after some slice
//! begins a chord and the reading ranked first at the end does not, with the readings offered there.
//!
//! The readings offered for the spans of the reading ranked first at the end are listed with those spans.
//! A listener at a moment may hold a chord that begins elsewhere, and what was offered for it
//! is read here, so that the listener's view needs nothing of the reading ranked first at the end.

use super::key::status::KeyStatusOutput;
use super::offers::OffersOutput;
use crate::engine::path::SegmentReading;
use crate::engine::search::Analysis;
use crate::heard::Heard;
use crate::score::slicing::Slice;
use serde::Serialize;
use std::collections::BTreeSet;

/// What was offered where a held reading begins a chord.
#[derive(Serialize)]
pub struct HeldStartOutput {
    /// The slice at which the chord begins.
    pub slice: usize,
    pub start: f64,
    pub measure: String,
    /// The readings offered for the slice, as a span's `offered` gives them for its first slice.
    pub offered: OffersOutput,
    /// The readings offered for the slice once settled, as a span's `settled` gives them.
    pub settled: OffersOutput,
    /// Whether the key of the slice is settled or open, as a span's `key_status` gives it.
    pub key_status: Option<KeyStatusOutput>,
}

/// Returns, in order, the slices at which the reading held after some slice begins a segment
/// and the reading ranked first at the end, whose segments are `top`, does not.
pub fn held_start_slices(analysis: &Analysis, slices: &[Slice], top: &[SegmentReading]) -> Vec<usize> {
    let held = Heard::moments(analysis, slices, 0.0).flat_map(|heard| heard.held_reading());
    let mut starts: BTreeSet<usize> = held.map(|s| s.slices.0).collect();
    for segment in top {
        starts.remove(&segment.slices.0);
    }
    starts.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::path::settled_segments;
    use crate::engine::ruleset::{RuleSet, Weights};
    use crate::engine::search::analyze;
    use crate::engine::test_layers::slice_of;
    use crate::offers::config::OfferConfig;
    use crate::rules::default_rules;

    /// The slices and analysis of A minor, C, D7, G, in which the listener first hears
    /// a chord in a key that the reading ranked first at the end gives up.
    fn revised() -> (Vec<Slice>, Analysis) {
        let a_minor = [("A", 45), ("C", 64), ("E", 69)];
        let c = [("C", 48), ("E", 64), ("G", 67)];
        let d7 = [("D", 50), ("F#", 66), ("A", 69), ("C", 72)];
        let g = [("G", 43), ("B", 62), ("D", 67)];
        let chords: [&[(&str, i32)]; 4] = [&a_minor, &c, &d7, &g];
        let slices: Vec<Slice> =
            chords.iter().enumerate().map(|(i, chord)| slice_of(i as f64, chord)).collect();
        let rules = RuleSet::new(default_rules(), &Weights::new()).unwrap();
        let analysis = analyze(&slices, &rules, &OfferConfig::default().engine);
        (slices, analysis)
    }

    #[test]
    fn no_held_start_is_the_start_of_a_span_of_the_final_reading() {
        let (slices, analysis) = revised();
        let top = settled_segments(&analysis, &slices);
        let starts = held_start_slices(&analysis, &slices, &top);
        assert!(starts.iter().all(|at| top.iter().all(|segment| segment.slices.0 != *at)));
    }

    #[test]
    fn every_start_of_a_held_segment_is_a_held_start_or_begins_a_span() {
        let (slices, analysis) = revised();
        let top = settled_segments(&analysis, &slices);
        let starts = held_start_slices(&analysis, &slices, &top);
        let known = |at: usize| starts.contains(&at) || top.iter().any(|segment| segment.slices.0 == at);
        let mut held = Heard::moments(&analysis, &slices, 0.0).flat_map(|heard| heard.held_reading());
        assert!(held.all(|s| known(s.slices.0)));
    }
}
