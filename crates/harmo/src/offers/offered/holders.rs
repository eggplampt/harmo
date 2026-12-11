//! The readings offered for a moment: those the beam holds within the offer margin, and those the offer rules add.

use crate::engine::history::segment_at;
use crate::engine::layers::ranking::Ranking;
use crate::engine::model::{Function, KeyHypothesisId};
use crate::engine::search::Analysis;
use crate::heard::{Heard, lagged_slice};
use crate::offers::config::OfferConfig;
use crate::offers::offer::OFFER_RULES;
use crate::offers::offer::filter::{Candidate, is_left_out};
use crate::offers::offer::pool::OfferPool;
use crate::score::slicing::Slice;
use crate::theory::label::Label;

/// Returns the beam as it stood `lag` quarter notes after the slice `at` began, best first.
pub fn lagged_beam(analysis: &Analysis, slices: &[Slice], at: usize, lag: f64) -> Option<Ranking<Function>> {
    analysis.layers.key.ranking(lagged_slice(slices, at, lag))
}

pub fn offered_at(analysis: &Analysis, slices: &[Slice], at: usize, config: &OfferConfig) -> Vec<Label> {
    let heard = Heard::at(analysis, slices, at, config.offer_lag);
    OfferPool::heard(&heard).map_or(vec![], |pool| offered_from(&heard, &pool, config))
}

/// Returns the distinct readings of the slice heard now that `pool` offers under the offer count and margin.
pub fn offered_from(heard: &Heard, pool: &OfferPool, config: &OfferConfig) -> Vec<Label> {
    offered_holders(heard, pool, config).into_iter().map(|(_, label)| label).collect()
}

/// Where the offered readings are chosen: within the offer margin, up to the offer count, past the offer filter.
pub const OFFER_CODE: &str = concat!(file!(), ":", line!());

/// Returns the readings that `offered_from` gives, best first,
/// each with the best hypothesis of `pool` holding it.
pub fn offered_holders(
    heard: &Heard,
    pool: &OfferPool,
    config: &OfferConfig,
) -> Vec<(KeyHypothesisId, Label)> {
    let mut offered: Vec<(KeyHypothesisId, Label)> = Vec::new();
    // Readings that the offer filter leaves out, which still take up a place in the list.
    let mut held_places: Vec<Label> = Vec::new();
    let (merged_last, held): (Vec<_>, Vec<_>) = pool
        .within(heard, config.offer_margin)
        .partition(|&h| config.merged_offers.is_some() && pool.is_merged(h));
    take_within(heard, config, &held, (&mut offered, &mut held_places), config.offer_count);
    for (index, rule) in OFFER_RULES.iter().enumerate() {
        if config.offers_by(index)
            && let Some(added) = (rule.add)(heard, pool, config, &offered)
        {
            offered.push(added);
        }
    }
    if let Some(count) = config.merged_offers {
        let limit = config.offer_count.min(offered.len() + held_places.len() + count);
        take_within(heard, config, &merged_last, (&mut offered, &mut held_places), limit);
    }
    offered
}

/// Adds to `offered` the distinct readings of `hypotheses`, in order, past the offer filter, until the list,
/// with the places of readings the filter leaves out, holds `limit`.
fn take_within(
    heard: &Heard,
    config: &OfferConfig,
    hypotheses: &[KeyHypothesisId],
    (offered, held_places): (&mut Vec<(KeyHypothesisId, Label)>, &mut Vec<Label>),
    limit: usize,
) {
    for &hypothesis in hypotheses {
        if offered.len() + held_places.len() >= limit {
            break;
        }
        let Some(label) = heard.reading_at(hypothesis, heard.now()) else {
            continue;
        };
        let candidate = Candidate { hypothesis, label: &label, at: heard.now() };
        let is_new = !offered.iter().any(|(_, seen)| *seen == label) && !held_places.contains(&label);
        if !is_new {
            continue;
        }
        if is_left_out(heard, config.offer_filter, &candidate, offered) {
            held_places.push(label);
        } else {
            offered.push((hypothesis, label));
        }
    }
}

/// Returns the label that the hypothesis `hypothesis` gives the slice `at`.
pub fn reading_at(analysis: &Analysis, hypothesis: KeyHypothesisId, at: usize) -> Option<Label> {
    segment_at(analysis, hypothesis, at).map(|segment| segment.label())
}
