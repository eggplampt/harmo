//! Round 30: adds to the chords offered at a moment the figure heard at the beat
//! inside a leading harmony, as a rival chord that takes no place in the beam.
//! A figure is the chord member in the bass and whether the seventh sounds;
//! the harmony (key, root and triad) is that of a hypothesis the offers are drawn from.

use super::layer_offers::{ChordName, LayerOffers};
use super::offer_pool::OfferPool;
use super::probe_figures_reading::{figure_between, harmony_of};
use super::runner::EvalConfig;
use crate::engine::history::segment_at;
use crate::engine::model::KeyHypothesisId;
use crate::engine::search::Analysis;
use crate::score::slicing::Slice;

/// The metric level from which a slice's onset counts as a beat.
const BEAT_LEVEL: u8 = 2;

/// Which beat figures are added to the chords offered.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FigureOffers {
    #[default]
    Off,
    /// The figure inside the leading hypothesis's harmony, beyond the limit on chords offered.
    Leader,
    /// The figures inside the two best hypotheses' harmonies that differ, beyond the limit.
    TwoHarmonies,
    /// The figure inside the leading hypothesis's harmony, in the last place when the list is full.
    LeaderInLimit,
}

impl FigureOffers {
    pub fn parse(value: &str) -> Result<FigureOffers, String> {
        match value {
            "0" => Ok(FigureOffers::Off),
            "1" => Ok(FigureOffers::Leader),
            "2" => Ok(FigureOffers::TwoHarmonies),
            "3" => Ok(FigureOffers::LeaderInLimit),
            other => Err(format!("unknown --figure-offers {other}: use 0, 1, 2 or 3")),
        }
    }
}

/// The moment whose offers are completed: the slices, the slice offered for,
/// and the last slice heard when the offers are made.
pub struct Moment<'a> {
    pub slices: &'a [Slice],
    pub at: usize,
    pub heard: usize,
}

/// Adds the beat figures that the configuration asks for to the chords offered at the moment.
pub fn add_figures(
    offers: &mut LayerOffers,
    (analysis, pool): (&Analysis, &OfferPool),
    moment: &Moment,
    config: &EvalConfig,
) {
    let (mode, count) = (config.figure_offers, config.offer_count);
    if mode == FigureOffers::Off {
        return;
    }
    let harmonies = if mode == FigureOffers::TwoHarmonies { 2 } else { 1 };
    let hypotheses: Vec<KeyHypothesisId> = pool.within(analysis, config.chord_offer_margin).collect();
    for chord in beat_figures(analysis, &hypotheses, moment, harmonies) {
        if offers.chords.contains(&chord) {
            continue;
        }
        if mode == FigureOffers::LeaderInLimit && offers.chords.len() >= count {
            offers.chords.pop();
        }
        offers.chords.push(chord);
    }
}

/// Returns the figures heard at the moment's beat inside the harmonies of the hypotheses,
/// at most `harmonies` of them, best first.
fn beat_figures(
    analysis: &Analysis,
    hypotheses: &[KeyHypothesisId],
    moment: &Moment,
    harmonies: usize,
) -> Vec<ChordName> {
    let mut seen = Vec::new();
    let mut figures = Vec::new();
    for &hypothesis in hypotheses {
        let Some(segment) = segment_at(analysis, hypothesis, moment.at) else { continue };
        let label = segment.label();
        if seen.contains(&harmony_of(&label)) {
            continue;
        }
        seen.push(harmony_of(&label));
        let window = beat_window(moment, segment.heard.start as usize);
        figures.push(ChordName::of(&figure_between(moment.slices, label, window)));
        if figures.len() == harmonies {
            break;
        }
    }
    figures
}

/// Returns the span in which the beat's figure is read: from the beat's onset, or the segment's start
/// if later, to the next beat, cut at two quarter notes after the onset and at the end of the last slice heard.
fn beat_window(moment: &Moment, segment_start: usize) -> (f64, f64) {
    let slices = moment.slices;
    let onset = (segment_start..=moment.at)
        .rev()
        .find(|&i| slices[i].metric_level >= BEAT_LEVEL)
        .unwrap_or(segment_start);
    let next_beat = (moment.at + 1..slices.len()).find(|&i| slices[i].metric_level >= BEAT_LEVEL);
    let heard_end = slices[moment.heard].start + slices[moment.heard].duration;
    let end = next_beat.map_or(heard_end, |i| slices[i].start).min(heard_end);
    (slices[onset].start, end.min(slices[onset].start + 2.0))
}
