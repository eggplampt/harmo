use harmo_bench::headline::figures::*;
use harmo_bench::offered::counts::ThinCounts;
use harmo_bench::offered::counts::{LayerCounts, OfferedCounts};

#[test]
fn a_saved_piece_without_settled_offers_has_no_best_offered_figure() {
    let piece =
        PieceCounts { practical: None, offered: None, layers: None, shared: None, layer_alternatives: None };
    assert_eq!(Figure::Best(Layer::Whole).ratios(&piece), None);
}

#[test]
fn the_alternatives_are_shares_of_the_alternatives() {
    let offered = OfferedCounts {
        frames: 4,
        alternatives: LayerCounts { whole: [1, 0, 0, 1], ..LayerCounts::default() },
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
        alternatives: LayerCounts { key: [1, 0, 0, 2], ..LayerCounts::default() },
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
    assert_eq!((ratios[3].part, ratios[3].whole, ratios[3].scale), (2.0, 4.0, 1.0));
}

#[test]
fn the_acceptable_share_counts_the_moments_whose_best_offered_is_not_unexplained() {
    let offered = OfferedCounts {
        frames: 4,
        best: LayerCounts { whole: [1, 1, 0, 2], ..LayerCounts::default() },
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
    let thin = ThinCounts { frames: 2, best: LayerCounts { whole: [1, 0, 0, 1], ..LayerCounts::default() } };
    let offered = OfferedCounts {
        frames: 4,
        best: LayerCounts { whole: [1, 1, 0, 2], ..LayerCounts::default() },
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
fn the_earned_figure_takes_twice_the_unexplained_alternatives_from_the_acceptable_ones() {
    let offered = OfferedCounts {
        frames: 4,
        alternatives: LayerCounts { whole: [1, 1, 1, 1], key: [0, 0, 0, 1], chord: [2, 0, 0, 0] },
        ..OfferedCounts::default()
    };
    let piece = PieceCounts {
        practical: None,
        offered: Some(&offered),
        layers: None,
        shared: None,
        layer_alternatives: None,
    };
    let parts: Vec<f64> = Figure::Earned.ratios(&piece).unwrap().iter().map(|r| r.part).collect();
    assert_eq!(parts, vec![1.0, -2.0, 2.0]);
}
