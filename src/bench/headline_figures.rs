//! The figures of `bench`'s default output, each a list of ratios of counts summed over a set's pieces,
//! read alike from a piece evaluated now and from a piece of a saved run.

use super::bootstrap_stability::PieceStability;
use super::layer_coverage::LayerCoverage;
use super::offered_counts::{LayerCounts, OfferedCounts};
use super::practical_counts::{CategoryCounts, PracticalCounts, by_category};
use super::report::PieceRecord;
use super::report_practical::STANDARD_DELAY;
use super::runner::PieceResult;

/// The counts of one piece that the figures are read from. A saved run may lack some of them.
#[derive(Clone, Copy)]
pub struct PieceCounts<'a> {
    pub practical: Option<&'a PracticalCounts>,
    pub offered: Option<&'a OfferedCounts>,
    pub layers: Option<&'a LayerCoverage>,
    pub stability: Option<PieceStability>,
}

impl<'a> PieceCounts<'a> {
    pub fn of_result(result: &'a PieceResult) -> PieceCounts<'a> {
        PieceCounts {
            practical: Some(&result.practical),
            offered: Some(&result.offered),
            layers: result.agreement.as_ref().map(|agreement| &agreement.layers),
            stability: Some(PieceStability::of(result)),
        }
    }

    pub fn of_record(record: &'a PieceRecord) -> PieceCounts<'a> {
        PieceCounts {
            practical: record.practical.as_ref(),
            offered: record.offered.as_ref(),
            layers: record.coverage.as_ref().and_then(|coverage| coverage.layers.as_ref()),
            stability: record.stability,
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
    /// Each alternative beside the first reading offered, by group.
    Alternatives(Layer),
    /// The alternatives of each group per moment. Leaving out a whole reading changes the shares of the
    /// other alternatives but not their number per moment.
    AlternativesPerMoment(Layer),
    /// The mean number of readings offered at each moment.
    MeanOffered,
    /// Where two experts differ, how often both their readings are offered: key, chord, key and chord.
    BothOffered,
    /// How much of the music has an unexplained reading listed ahead of one that is not.
    Order,
    /// The settled key's changes per bar, and the main expert's.
    KeyChanges,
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
    fn percent(part: u64, whole: u64) -> Ratio {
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
            Figure::Alternatives(layer) => {
                let counts = of_layer(&piece.offered?.alternatives, layer);
                shares(counts, counts.iter().sum())
            }
            Figure::AlternativesPerMoment(layer) => {
                let offered = piece.offered?;
                let counts = of_layer(&offered.alternatives, layer);
                counts.iter().map(|&part| Ratio::per(part, offered.frames)).collect()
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
            Figure::Order => {
                let offered = piece.offered?;
                vec![Ratio::percent(offered.misordered, offered.frames)]
            }
            Figure::KeyChanges => {
                let stability = piece.stability?;
                vec![
                    Ratio::per(stability.settled_key, stability.bars),
                    Ratio::per(stability.expert_key, stability.bars),
                ]
            }
            Figure::AtTime => {
                let practical = piece.practical?;
                shares(&by_category(&practical.at_time[STANDARD_DELAY]), practical.frames)
            }
        })
    }
}

fn of_layer(counts: &LayerCounts, layer: Layer) -> &CategoryCounts {
    match layer {
        Layer::Whole => &counts.whole,
        Layer::Key => &counts.key,
        Layer::Chord => &counts.chord,
    }
}

fn shares(counts: &CategoryCounts, whole: u64) -> Vec<Ratio> {
    counts.iter().map(|&part| Ratio::percent(part, whole)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_piece_without_settled_offers_has_no_best_offered_figure() {
        let piece = PieceCounts { practical: None, offered: None, layers: None, stability: None };
        assert_eq!(Figure::Best(Layer::Whole).ratios(&piece), None);
    }

    #[test]
    fn the_alternatives_are_shares_of_the_alternatives() {
        let offered = OfferedCounts {
            frames: 4,
            alternatives: LayerCounts { whole: [1, 0, 0, 1], ..LayerCounts::default() },
            ..OfferedCounts::default()
        };
        let piece = PieceCounts { practical: None, offered: Some(&offered), layers: None, stability: None };
        let ratios = Figure::Alternatives(Layer::Whole).ratios(&piece).unwrap();
        assert_eq!(ratios[0].whole, 2.0);
    }

    #[test]
    fn the_alternatives_per_moment_divide_by_the_moments() {
        let offered = OfferedCounts {
            frames: 4,
            alternatives: LayerCounts { key: [1, 0, 0, 2], ..LayerCounts::default() },
            ..OfferedCounts::default()
        };
        let piece = PieceCounts { practical: None, offered: Some(&offered), layers: None, stability: None };
        let ratios = Figure::AlternativesPerMoment(Layer::Key).ratios(&piece).unwrap();
        assert_eq!((ratios[3].part, ratios[3].whole, ratios[3].scale), (2.0, 4.0, 1.0));
    }
}
