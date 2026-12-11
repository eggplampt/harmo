//! The figures of `bench`'s default output, each a list of ratios of counts summed over a set's pieces,
//! read alike from a piece evaluated now and from a piece of a saved run.

use super::checks::poor_weight;
use super::layer_coverage::LayerCoverage;
use super::layer_judged::LayerAlternatives;
use super::offered_counts::{LayerCounts, OfferedCounts};
use super::practical::ACCEPTABLE;
use super::practical_counts::{CategoryCounts, PracticalCounts, by_category, not_acceptable};
use super::report::PieceRecord;
use super::report_practical::STANDARD_DELAY;
use super::runner::PieceResult;
use super::shared_reading::SharedReading;

/// The counts of one piece that the figures are read from. A saved run may lack some of them.
#[derive(Clone, Copy)]
pub struct PieceCounts<'a> {
    pub practical: Option<&'a PracticalCounts>,
    pub offered: Option<&'a OfferedCounts>,
    pub layers: Option<&'a LayerCoverage>,
    pub shared: Option<&'a SharedReading>,
    pub layer_alternatives: Option<&'a LayerAlternatives>,
}

impl<'a> PieceCounts<'a> {
    pub fn of_result(result: &'a PieceResult) -> PieceCounts<'a> {
        PieceCounts {
            practical: Some(&result.practical),
            offered: Some(&result.offered),
            layers: result.agreement.as_ref().map(|agreement| &agreement.layers),
            shared: result.agreement.as_ref().map(|agreement| &agreement.shared),
            layer_alternatives: Some(&result.layer_alternatives),
        }
    }

    pub fn of_record(record: &'a PieceRecord) -> PieceCounts<'a> {
        PieceCounts {
            practical: record.practical.as_ref(),
            offered: record.offered.as_ref(),
            layers: record.coverage.as_ref().and_then(|coverage| coverage.layers.as_ref()),
            shared: record.coverage.as_ref().and_then(|coverage| coverage.shared.as_ref()),
            layer_alternatives: record.layer_alternatives.as_ref(),
        }
    }
}

/// Which layer of the readings offered a figure judges.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Layer {
    Whole,
    Key,
    Chord,
}

/// A figure of the default output.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Figure {
    /// The best of the readings offered at each moment, by group.
    Best(Layer),
    /// The share of the music where some reading offered is right, written differently or defensible: whole
    /// reading, key alone, chord alone. The moments whose notes state no chord are left out and judged apart.
    Acceptable,
    /// The same share over the moments whose notes state no chord (`thin_texture`).
    ThinAcceptable,
    /// The readings offered that are not acceptable (against a tendency or unexplained), whatever their rank, per
    /// moment: whole readings, key alone, chord alone.
    PoorPerMoment,
    /// Each alternative beside the first reading offered, by group.
    Alternatives(Layer),
    /// The alternatives of each group per moment. Leaving out a whole reading changes the shares of the
    /// other alternatives but not their number per moment.
    AlternativesPerMoment(Layer),
    /// Per moment, the readings offered that are right, written differently or defensible, whatever their rank,
    /// less the layer's `poor_weight` times those that are not: whole readings, key alone and chord alone. Its change is what a
    /// change that offers more poor readings must not lower.
    Earned,
    /// The mean number of readings offered at each moment.
    MeanOffered,
    /// The keys and chords offered by layer that are not acceptable, whatever their rank, per moment: key, chord.
    LayerPoor,
    /// Per moment, the keys and chords offered by layer that are right, written differently or defensible, less
    /// the layer's `poor_weight` times those that are not: key, chord.
    LayerEarned,
    /// Where two experts differ, how often both their readings are offered two bars on, each layer offered on its
    /// own: key, chord, key and chord.
    BothOffered,
    /// Where two experts give the same reading, how often a reading offered is right or written differently:
    /// whole reading, key alone, chord alone.
    SharedKept,
    /// How much of the music has a reading that is not acceptable listed ahead of one that is, for information.
    /// Against a run that recorded the order at each moment, `Headline::values` pairs it by moment instead.
    Order,
    /// The same share, never paired by moment.
    OrderShare,
    /// The reading held two quarter notes after each moment, by group.
    AtTime,
}

/// A ratio of two counts, shown multiplied by `scale`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ratio {
    pub part: f64,
    pub whole: f64,
    pub scale: f64,
}

impl Ratio {
    pub fn percent(part: u64, whole: u64) -> Ratio {
        Ratio { part: part as f64, whole: whole as f64, scale: 100.0 }
    }

    fn per(part: u64, whole: u64) -> Ratio {
        Ratio { part: part as f64, whole: whole as f64, scale: 1.0 }
    }
}

impl Figure {
    /// Returns the figure's ratios for a piece, or `None` where the piece lacks the counts.
    pub fn ratios(self, piece: &PieceCounts) -> Option<Vec<Ratio>> {
        Some(match self {
            Figure::Best(layer) => {
                let offered = piece.offered?;
                shares(of_layer(&offered.best, layer), offered.frames)
            }
            Figure::Acceptable => {
                let offered = piece.offered?;
                let thin = offered.thin.as_ref()?;
                let acceptable = |layer| -> u64 {
                    let all: u64 = of_layer(&offered.best, layer)[..ACCEPTABLE].iter().sum();
                    all - of_layer(&thin.best, layer)[..ACCEPTABLE].iter().sum::<u64>()
                };
                let frames = offered.frames - thin.frames;
                LAYERS.map(|layer| Ratio::percent(acceptable(layer), frames)).to_vec()
            }
            Figure::ThinAcceptable => {
                let thin = piece.offered?.thin.as_ref()?;
                let acceptable = |layer| of_layer(&thin.best, layer)[..ACCEPTABLE].iter().sum();
                LAYERS.map(|layer| Ratio::percent(acceptable(layer), thin.frames)).to_vec()
            }
            Figure::PoorPerMoment => {
                let offered = piece.offered?;
                let every = offered.every_offered()?;
                let poor = |layer| not_acceptable(of_layer(every, layer));
                LAYERS.map(|layer| Ratio::per(poor(layer), offered.frames)).to_vec()
            }
            Figure::Alternatives(layer) => {
                let counts = of_layer(&piece.offered?.alternatives, layer);
                shares(counts, counts.iter().sum())
            }
            Figure::AlternativesPerMoment(layer) => {
                let offered = piece.offered?;
                let counts = of_layer(&offered.alternatives, layer);
                counts.iter().map(|&part| Ratio::per(part, offered.frames)).collect()
            }
            Figure::Earned => {
                let offered = piece.offered?;
                let every = offered.every_offered()?;
                LAYERS
                    .map(|layer| earned(of_layer(every, layer), offered.frames, poor_weight(layer)))
                    .to_vec()
            }
            Figure::LayerPoor => {
                let layers = piece.layer_alternatives?;
                let (key, chord) = layers.every()?;
                [key, chord].map(|counts| Ratio::per(not_acceptable(&counts), layers.frames)).to_vec()
            }
            Figure::LayerEarned => {
                let layers = piece.layer_alternatives?;
                let (key, chord) = layers.every()?;
                [(key, Layer::Key), (chord, Layer::Chord)]
                    .map(|(counts, layer)| earned(&counts, layers.frames, poor_weight(layer)))
                    .to_vec()
            }
            Figure::MeanOffered => {
                let offered = piece.offered?;
                vec![Ratio::per(offered.readings, offered.frames)]
            }
            Figure::BothOffered => {
                let layers = piece.layers?;
                (0..3)
                    .map(|layer| Ratio::percent(layers.offered_both[layer], layers.disagreements[layer]))
                    .collect()
            }
            Figure::SharedKept => {
                let shared = piece.shared?;
                (0..3).map(|layer| Ratio::percent(shared.kept[layer], shared.agreed[layer])).collect()
            }
            Figure::Order | Figure::OrderShare => {
                let offered = piece.offered?;
                vec![Ratio::percent(offered.misordered, offered.frames)]
            }
            Figure::AtTime => {
                let practical = piece.practical?;
                shares(&by_category(&practical.at_time[STANDARD_DELAY]), practical.frames)
            }
        })
    }
}

/// The layers of the figures given for each: whole reading, key alone, chord alone.
pub const LAYERS: [Layer; 3] = [Layer::Whole, Layer::Key, Layer::Chord];

fn of_layer(counts: &LayerCounts, layer: Layer) -> &CategoryCounts {
    match layer {
        Layer::Whole => &counts.whole,
        Layer::Key => &counts.key,
        Layer::Chord => &counts.chord,
    }
}

/// How much the acceptable readings outweigh `weight` times the poor ones, per moment. The ratio is linear
/// in the counts, so its change is the change in acceptable readings per moment less `weight` times the
/// change in poor ones.
fn earned(counts: &CategoryCounts, frames: u64, weight: f64) -> Ratio {
    let acceptable: u64 = counts[..ACCEPTABLE].iter().sum();
    let poor = weight * not_acceptable(counts) as f64;
    Ratio { part: acceptable as f64 - poor, whole: frames as f64, scale: 1.0 }
}

fn shares(counts: &CategoryCounts, whole: u64) -> Vec<Ratio> {
    counts.iter().map(|&part| Ratio::percent(part, whole)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bench::offered_counts::ThinCounts;

    #[test]
    fn a_saved_piece_without_settled_offers_has_no_best_offered_figure() {
        let piece = PieceCounts {
            practical: None,
            offered: None,
            layers: None,
            shared: None,
            layer_alternatives: None,
        };
        assert_eq!(Figure::Best(Layer::Whole).ratios(&piece), None);
    }

    #[test]
    fn the_alternatives_are_shares_of_the_alternatives() {
        let offered = OfferedCounts {
            frames: 4,
            alternatives: LayerCounts { whole: [1, 0, 0, 0, 1], ..LayerCounts::default() },
            ..OfferedCounts::default()
        };
        let piece = PieceCounts {
            practical: None,
            offered: Some(&offered),
            layers: None,
            shared: None,
            layer_alternatives: None,
        };
        let ratios = Figure::Alternatives(Layer::Whole).ratios(&piece).unwrap();
        assert_eq!(ratios[0].whole, 2.0);
    }

    #[test]
    fn the_alternatives_per_moment_divide_by_the_moments() {
        let offered = OfferedCounts {
            frames: 4,
            alternatives: LayerCounts { key: [1, 0, 0, 0, 2], ..LayerCounts::default() },
            ..OfferedCounts::default()
        };
        let piece = PieceCounts {
            practical: None,
            offered: Some(&offered),
            layers: None,
            shared: None,
            layer_alternatives: None,
        };
        let ratios = Figure::AlternativesPerMoment(Layer::Key).ratios(&piece).unwrap();
        assert_eq!((ratios[4].part, ratios[4].whole, ratios[4].scale), (2.0, 4.0, 1.0));
    }

    #[test]
    fn the_acceptable_share_counts_the_moments_whose_best_offered_is_not_unexplained() {
        let offered = OfferedCounts {
            frames: 4,
            best: LayerCounts { whole: [1, 1, 0, 0, 2], ..LayerCounts::default() },
            thin: Some(Default::default()),
            ..OfferedCounts::default()
        };
        let piece = PieceCounts {
            practical: None,
            offered: Some(&offered),
            layers: None,
            shared: None,
            layer_alternatives: None,
        };
        assert_eq!(Figure::Acceptable.ratios(&piece).unwrap()[0].part, 2.0);
    }

    #[test]
    fn the_acceptable_share_leaves_out_the_moments_whose_notes_state_no_chord() {
        let thin =
            ThinCounts { frames: 2, best: LayerCounts { whole: [1, 0, 0, 0, 1], ..LayerCounts::default() } };
        let offered = OfferedCounts {
            frames: 4,
            best: LayerCounts { whole: [1, 1, 0, 0, 2], ..LayerCounts::default() },
            thin: Some(thin),
            ..OfferedCounts::default()
        };
        let piece = PieceCounts {
            practical: None,
            offered: Some(&offered),
            layers: None,
            shared: None,
            layer_alternatives: None,
        };
        let ratio = Figure::Acceptable.ratios(&piece).unwrap()[0];
        assert_eq!((ratio.part, ratio.whole), (1.0, 2.0));
    }

    #[test]
    fn the_earned_figure_takes_the_weighted_poor_readings_from_the_acceptable_ones() {
        let every = LayerCounts { whole: [1, 1, 1, 0, 1], key: [0, 0, 0, 0, 1], chord: [2, 0, 0, 0, 0] };
        let offered = OfferedCounts { frames: 4, readings: 4, every, ..OfferedCounts::default() };
        let piece = PieceCounts {
            practical: None,
            offered: Some(&offered),
            layers: None,
            shared: None,
            layer_alternatives: None,
        };
        let parts: Vec<f64> = Figure::Earned.ratios(&piece).unwrap().iter().map(|r| r.part).collect();
        let [whole, key] = [Layer::Whole, Layer::Key].map(poor_weight);
        assert_eq!(parts, vec![3.0 - whole, -key, 2.0]);
    }

    #[test]
    fn a_saved_run_without_every_reading_offered_has_no_poor_figure() {
        let offered = OfferedCounts { frames: 4, readings: 4, ..OfferedCounts::default() };
        let piece = PieceCounts {
            practical: None,
            offered: Some(&offered),
            layers: None,
            shared: None,
            layer_alternatives: None,
        };
        assert_eq!(Figure::PoorPerMoment.ratios(&piece), None);
    }
}
