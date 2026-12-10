//! The readings offered for a moment: those the beam holds within the offer margin, and those the offer rules add.

use crate::engine::history::segment_at;
use crate::engine::layers::ranking::Ranking;
use crate::engine::model::{Function, KeyHypothesisId};
use crate::engine::search::Analysis;
use crate::heard::{Heard, lagged_slice};
use crate::offers::added::moment_bass::moment_bass_reading;
use crate::offers::config::{OfferConfig, PIVOT_RULE};
use crate::offers::offer::beat_figure::{beat_figure_reading, struck_figure_reading};
use crate::offers::offer::filter::{Candidate, is_left_out};
use crate::offers::offer::pool::OfferPool;
use crate::offers::offer::recalled::chord::recalled_chord_reading;
use crate::offers::offer::recalled::key::recalled_key_reading;
use crate::offers::offer::related_keys::{KeyHeld, RelatedKeyOffers, places_change_elsewhere};
use crate::offers::offer::remembered_bass::remembered_bass_reading;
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
    let rule = |bit: u8| config.offer_rules & (1 << bit) != 0;
    let related = related_key_reading(heard, pool, config, &offered, false).filter(|_| rule(0));
    let figure = || beat_figure_reading(heard, &offered).filter(|_| config.offer_count >= 2 && rule(1));
    let is_alone = offered.len() == 1;
    let pivot =
        || related_key_reading(heard, pool, config, &offered, true).filter(|_| is_alone && rule(PIVOT_RULE));
    let added = related.or_else(figure).or_else(pivot);
    offered.extend(added);
    if offered.len() == 1 && config.offer_count >= 2 && rule(3) {
        let recalled = recalled_key_reading(heard, config, &offered[0].1);
        offered.extend(recalled);
    }
    // The chord heard at the time goes at the end of any list with room: it adds an acceptable reading behind
    // those offered more often than an unexplained one (unlike the key, which is recalled only beside a lone reading).
    if offered.len() < config.offer_count
        && rule(4)
        && let Some(&(_, first)) = offered.first()
        && let Some(recalled) = recalled_chord_reading(heard, config, &first)
        && !offered.iter().any(|(_, label)| *label == recalled.1)
    {
        offered.push(recalled);
    }
    // The first reading as heard at the beat goes after them, beside other readings, where its bass is struck on
    // the beat: such figures are acceptable more than twice as often as unexplained (round 49).
    if offered.len() < config.offer_count
        && rule(5)
        && let Some(figure) = struck_figure_reading(heard, &offered)
    {
        offered.push(figure);
    }
    // Then the first reading as heard over the bass sounding at the moment: judged blind, such readings were
    // plausible at 23 of 40 judgements and wrong at 7 (round 66).
    if offered.len() < config.offer_count
        && rule(8)
        && let Some(reading) = moment_bass_reading(heard, &offered)
    {
        offered.push(reading);
    }
    // Last, the first reading over the root remembered as the bass below the notes sounding, where it was struck on
    // a strong beat: such readings are acceptable about twice as often as unexplained (round 51).
    if offered.len() < config.offer_count
        && rule(6)
        && let Some(remembered) = remembered_bass_reading(heard, &offered)
    {
        offered.push(remembered);
    }
    // Then the first reading's chord as the tonic of its own key, where the first reading heard the chord before
    // it as applied to this one: the same arrival heard as a change of key (round 61).
    if offered.len() < config.offer_count
        && rule(7)
        && let Some(arrival) =
            crate::offers::offer::tonic_arrival::tonic_arrival_reading(heard, pool, &offered)
    {
        offered.push(arrival);
    }
    // Then, beside other readings, the first reading's chord in another key that its interpretation holds near the
    // moment, as where it stands alone (round 61).
    if offered.len() > 1 && offered.len() < config.offer_count && rule(PIVOT_RULE) {
        let found = related_key_reading(heard, pool, config, &offered, true);
        offered.extend(found.filter(|(_, label)| !offered.iter().any(|(_, seen)| seen == label)));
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

/// Returns, where no reading but the first is offered within the offer margin, the best-scoring reading of the
/// first reading's chord in a related key that `related_key_offers` admits, whatever its score gap; or, with
/// `pivot`, in another key that the first reading's interpretation holds near the moment (`places_change_elsewhere`):
/// beside other readings, before the moment or in the music heard since; beside the first alone, only a key the
/// music has moved into since the moment, since a key it has left was mostly judged wrong there.
fn related_key_reading(
    heard: &Heard,
    pool: &OfferPool,
    config: &OfferConfig,
    offered: &[(KeyHypothesisId, Label)],
    pivot: bool,
) -> Option<(KeyHypothesisId, Label)> {
    let (first_holder, first) = match offered {
        [only] => only,
        [first, ..] if pivot => first,
        _ => return None,
    };
    if config.offer_count < 2 || config.related_key_offers == RelatedKeyOffers::Off {
        return None;
    }
    let reading =
        |hypothesis: KeyHypothesisId| Some((hypothesis, heard.reading_at(hypothesis, heard.now())?));
    let is_beyond = |n: KeyHypothesisId| pool.best - pool.score(heard, n) > config.offer_margin;
    let beyond = pool.hypotheses.iter().filter(|&&n| is_beyond(n) && !pool.is_merged(n));
    let admits = |(_, label): &(KeyHypothesisId, Label)| {
        if pivot {
            let held = if offered.len() == 1 { KeyHeld::Since } else { KeyHeld::Near };
            places_change_elsewhere(heard, (*first_holder, first), label, held)
        } else {
            config.related_key_offers.admits(label, first)
        }
    };
    beyond.filter_map(|&n| reading(n)).find(admits)
}

/// Returns the label that the hypothesis `hypothesis` gives the slice `at`.
pub fn reading_at(analysis: &Analysis, hypothesis: KeyHypothesisId, at: usize) -> Option<Label> {
    segment_at(analysis, hypothesis, at).map(|segment| segment.label())
}
