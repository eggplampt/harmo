//! Counts how many labeled cadences the cadences of the reading ranked first at the end offer, counting their alternatives:
//! those their own key reading may make, and those the beam's other hypotheses imply for the same arrival.

use super::cadence_labels::CadenceLabels;
use super::cadence_match::CADENCE_TOLERANCE;
use super::runner::EvalConfig;
use crate::cadence::CadenceKind;
use crate::cadence::reader::judgments_top;
use crate::engine::search::Analysis;
use crate::output::cadence_offers::rank_cadence;
use crate::score::slicing::Slice;

const KINDS: usize = CadenceKind::ALL.len();

/// Labeled cadences offered by the first-ranked reading's cadences and their alternatives, by the label's type.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OfferedCadences {
    /// Labels whose type and arrival a cadence of the reading ranked first at the end, or one of its alternatives, gives.
    pub offered: [u64; KINDS],
    /// Labels that the first-ranked reading's cadences and the alternatives of their own key reading give.
    pub offered_within: [u64; KINDS],
    /// Cadences of the reading ranked first at the end, and the cadence readings offered for them, counting no cadence.
    pub arrivals: u64,
    pub readings: u64,
}

impl OfferedCadences {
    pub fn merge(&mut self, other: &OfferedCadences) {
        for kind in 0..KINDS {
            self.offered[kind] += other.offered[kind];
            self.offered_within[kind] += other.offered_within[kind];
        }
        self.arrivals += other.arrivals;
        self.readings += other.readings;
    }
}

/// A cadence reading offered at a time, and whether the first-ranked reading's own key reading holds it.
struct Offer {
    time: f64,
    kind: CadenceKind,
    is_within: bool,
}

/// Counts the labels of a piece that the first-ranked reading's cadences offer, with their alternatives.
pub fn count_offered(
    analysis: &Analysis,
    slices: &[Slice],
    config: &EvalConfig,
    labels: Option<&CadenceLabels>,
) -> OfferedCadences {
    let mut counts = OfferedCadences::default();
    let mut offers = Vec::new();
    for judgment in judgments_top(analysis, slices, config.offer_lag) {
        let cadence = judgment.cadence();
        let time = slices[cadence.slice].start;
        offers.push(Offer { time, kind: cadence.kind, is_within: true });
        let ranking = rank_cadence(analysis, slices, config, &judgment);
        counts.arrivals += 1;
        counts.readings += 1 + ranking.alternatives.len() as u64;
        for alternative in ranking.alternatives {
            let Some(kind) = alternative.cadence.and_then(|c| CadenceKind::parse(c.kind)) else { continue };
            let time = alternative.time.unwrap_or(time);
            offers.push(Offer { time, kind, is_within: alternative.within_reading });
        }
    }
    for label in labels.map_or(&[][..], |l| &l.labels[..]) {
        let Some(kind) = label.kind else { continue };
        let gives = |offer: &&Offer| {
            offer.kind == kind && (offer.time - label.time).abs() <= CADENCE_TOLERANCE + 1e-6
        };
        counts.offered[kind as usize] += u64::from(offers.iter().any(|o| gives(&o)));
        counts.offered_within[kind as usize] +=
            u64::from(offers.iter().filter(|o| o.is_within).any(|o| gives(&o)));
    }
    counts
}
