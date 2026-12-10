//! How many spans of the reading ranked first at the end `analyze` would mark as open to interpretation (`?`)
//! at several interpretive margins.
//!
//! A span is marked when the joint list of readings for its first slice,
//! taken within the interpretive margin, holds a reading other than its own.
//! A reading here is the label with the category of the chord in its key.

use super::offer::pool::OfferPool;
use crate::engine::model::{Category, KeyHypothesisId};
use crate::engine::path::{SegmentReading, settled_segments};
use crate::engine::search::Analysis;
use crate::heard::Heard;
use crate::offers::config::OfferConfig;
use crate::offers::offered::holders::offered_holders;
use crate::score::slicing::Slice;
use crate::theory::label::Label;
use serde::{Deserialize, Serialize};

/// The interpretive margins at which spans are counted.
pub const MARGINS: [f32; 4] = [0.5, 1.0, 2.0, 4.0];

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct InterpretiveSpans {
    pub spans: u64,
    /// The spans marked at each of `MARGINS`.
    pub marked: [u64; MARGINS.len()],
}

impl InterpretiveSpans {
    pub fn merge(&mut self, other: &InterpretiveSpans) {
        self.spans += other.spans;
        (0..MARGINS.len()).for_each(|m| self.marked[m] += other.marked[m]);
    }
}

/// Counts the spans of the piece's first-ranked reading, and those marked at each margin.
pub fn interpretive_spans(analysis: &Analysis, slices: &[Slice], config: &OfferConfig) -> InterpretiveSpans {
    let mut counts = InterpretiveSpans::default();
    for segment in settled_segments(analysis, slices) {
        counts.spans += 1;
        for (m, &margin) in MARGINS.iter().enumerate() {
            let config = OfferConfig { interpretive_margin: margin, ..config.clone() };
            counts.marked[m] += is_interpretive(analysis, slices, &segment, &config) as u64;
        }
    }
    counts
}

/// Reports whether the joint list for the segment's first slice, taken within the interpretive margin,
/// holds another reading.
pub fn is_interpretive(
    analysis: &Analysis,
    slices: &[Slice],
    segment: &SegmentReading,
    config: &OfferConfig,
) -> bool {
    let at = segment.slices.0;
    let heard = Heard::at(analysis, slices, at, config.offer_lag);
    let Some(pool) = heard.latest_beam().and_then(|beam| OfferPool::of_beam(&heard, beam)) else {
        return false;
    };
    let own = (segment.label, segment.reading.function.category);
    let category = |holder| heard.segment_at(holder, at).map_or(Category::Diatonic, |s| s.function.category);
    let reading = |(holder, label): (KeyHypothesisId, Label)| (label, category(holder));
    let config = OfferConfig {
        offer_margin: config.interpretive_margin,
        related_key_offers: super::offer::related_keys::RelatedKeyOffers::Off,
        ..config.clone()
    };
    offered_holders(&heard, &pool, &config).into_iter().map(reading).any(|offer| offer != own)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::ruleset::{RuleSet, Weights};
    use crate::engine::search::{Config, analyze};
    use crate::output::analysis::{Status, build_output};
    use crate::rules::default_rules;
    use crate::score::musicxml::read_score;
    use crate::score::slicing::slice_score;
    use std::path::Path;

    fn cadence() -> InterpretiveSpans {
        let score = read_score(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/cadence.musicxml"
        )))
        .unwrap();
        let slices = slice_score(&score);
        let rules = RuleSet::new(default_rules(), &Weights::new()).unwrap();
        interpretive_spans(&analyze(&slices, &rules, &Config::default()), &slices, &OfferConfig::default())
    }

    /// Counts the spans that `analyze` marks as interpretive on the cadence at the margin `margin`.
    fn marked_by_analyze(margin: f32) -> u64 {
        marked_by_analyze_with(OfferConfig { interpretive_margin: margin, ..OfferConfig::default() })
    }

    fn marked_by_analyze_with(config: OfferConfig) -> u64 {
        let score = read_score(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/cadence.musicxml"
        )))
        .unwrap();
        let slices = slice_score(&score);
        let rules = RuleSet::new(default_rules(), &Weights::new()).unwrap();
        let output =
            build_output(&score, &slices, &analyze(&slices, &rules, &config.engine), &rules, &config);
        output.segments.iter().filter(|s| s.status == Status::Interpretive).count() as u64
    }

    #[test]
    fn spans_are_marked_as_analyze_marks_them_at_a_narrow_margin() {
        assert_eq!(cadence().marked[0], marked_by_analyze(MARGINS[0]));
    }

    #[test]
    fn spans_are_marked_as_analyze_marks_them_at_the_widest_margin() {
        assert_eq!(cadence().marked[3], marked_by_analyze(MARGINS[3]));
    }

    #[test]
    fn the_offer_margin_does_not_change_the_spans_marked() {
        let config = OfferConfig {
            interpretive_margin: MARGINS[0],
            offer_margin: MARGINS[3],
            ..OfferConfig::default()
        };
        assert_eq!(cadence().marked[0], marked_by_analyze_with(config));
    }

    #[test]
    fn a_wider_margin_marks_no_fewer_spans() {
        let marked = cadence().marked;
        assert!(marked.windows(2).all(|pair| pair[0] <= pair[1]));
    }

    #[test]
    fn no_more_spans_are_marked_than_there_are() {
        let counts = cadence();
        assert!(counts.marked.iter().all(|&marked| marked <= counts.spans));
    }

    #[test]
    fn merging_adds_marked_spans() {
        let mut counts = InterpretiveSpans { spans: 2, marked: [1, 1, 2, 2] };
        counts.merge(&InterpretiveSpans { spans: 1, marked: [0, 1, 1, 1] });
        assert_eq!(counts.marked, [1, 2, 3, 3]);
    }
}
