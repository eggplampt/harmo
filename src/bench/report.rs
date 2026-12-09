//! Summarizes evaluation results by benchmark set, prints them, and saves them as run records.

use super::bootstrap_delay::PieceDelays;
use super::bootstrap_peer::{PiecePeer, ratio_intervals};
use super::bootstrap_practical::share_intervals;
use super::bootstrap_stability::PieceStability;
use super::calibration::Calibration;
use super::closure_counts::PieceClosure;
use super::equivalence::EQUIVALENCES;
use super::interpretive_spans::InterpretiveSpans;
use super::key_status_counts::KeyStatusCounts;
use super::layer_coverage::{LAYERS, LayerCoverage, LayerSummary};
use super::metrics::{Accuracy, Agreement, AgreementSummary, FEATURES, MATCHED_FEATURES};
use super::offer_delay::{DELAY_LAYERS, DelaySummary, OfferDelays};
use super::offered_counts::OfferedCounts;
use super::peer_agreement::{PEER_MEASURES, PeerCounts, PeerSummary};
use super::practical_counts::PracticalCounts;
use super::practice_explained::PracticeSummary;
use super::quantiles::{Quantiles, quantiles};
use super::runner::PieceResult;
use super::stability::Stability;
use super::surface_counts::SurfaceCounts;
use crate::engine::search_timing::SearchTiming;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// AugmentedNet's published accuracies on the subsets of its test set that we can also evaluate.
/// Source: AugmentedNet README, table "AugmentedNet vs. other models" (Nápoles López,
/// Gotham and Fujinaga 2021), model "AugN" trained on the full dataset.
/// The TAVERN figures cover both of its analyses, while the benchmark scores only the first.
pub const AUGMENTEDNET_REFERENCE: &[(&str, [f64; 6])] = &[
    ("anet-test-wir", [0.818, 0.692, 0.859, 0.903, 0.903, 0.564]),
    ("anet-test-abc_dcml", [0.836, 0.656, 0.780, 0.769, 0.789, 0.445]),
    ("anet-test-wirwtc", [0.772, 0.697, 0.750, 0.744, 0.827, 0.462]),
    ("anet-test-haydnsun", [0.812, 0.629, 0.802, 0.827, 0.865, 0.486]),
    ("anet-test-tavern", [0.887, 0.600, 0.774, 0.788, 0.815, 0.426]),
    ("anet-test-bps", [0.850, 0.734, 0.790, 0.734, 0.844, 0.454]),
];

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SetRecord {
    pub name: String,
    pub pieces: usize,
    pub frames: u64,
    /// Rates for each of `FEATURES`. Runs saved before a feature was added lack its rate.
    pub rates: Vec<f64>,
    /// The mean number of distinct readings offered per frame. Older runs lack it.
    #[serde(default)]
    pub mean_offered: Option<f64>,
    pub agreement: Option<AgreementSummary>,
    /// Frames that each equivalence credits under the equivalents measure
    /// but the exact measure does not, by the equivalence's name. Older runs lack it.
    #[serde(default)]
    pub equivalence_credits: Option<BTreeMap<String, u64>>,
    /// How soon each expert reading is offered, for each of `DELAY_LAYERS`, when it was measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer_delays: Option<Vec<DelaySummary>>,
    /// The quantiles over pieces of the revision window, in quarter notes. Older runs lack it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision_window: Option<Quantiles>,
    /// How often keys and chords change. Older runs lack it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stability: Option<Stability>,
    /// How often readings at each score gap match the main analyst, when measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calibration: Option<Calibration>,
    /// How many spans of the reading ranked first at the end would be marked open at each margin, when measured.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub interpretive_spans: Option<InterpretiveSpans>,
    /// How often the key held at the moment is open, and how often it is right when open and when settled.
    /// Older runs lack it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_status: Option<KeyStatusCounts>,
    /// The first-ranked reading's accuracy in each class of the surface split. Older runs lack it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<SurfaceCounts>,
    /// The practical verdicts on the reading ranked first at the end and on the reading at the time. Older runs lack them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub practical: Option<PracticalCounts>,
    /// The low and high ends of the 95% interval of each practical category's share of the reading ranked first at the end,
    /// in percent, from resampling the set's pieces. Older runs lack them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub practical_intervals: Option<Vec<(f64, f64)>>,
    /// The practical verdicts on the readings offered once settled. Older runs lack them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offered: Option<OfferedCounts>,
}

/// The column names of the expert-agreement figures: the matched features, then "full eq".
pub fn agreement_features() -> Vec<&'static str> {
    FEATURES[..MATCHED_FEATURES].iter().copied().chain(["full eq"]).collect()
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PieceRecord {
    pub id: String,
    pub frames: u64,
    pub rates: Vec<f64>,
    pub seconds: f64,
    /// Where the piece's analysts disagree, per feature. Older runs and single-analysis pieces lack it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coverage: Option<PieceCoverage>,
    /// The first-ranked reading's accuracy in each class of the surface split. Older runs lack it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<SurfaceCounts>,
    /// The counts behind the piece's settled key changes per bar and share of open frames.
    /// Older runs lack them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stability: Option<PieceStability>,
    /// The counts behind the piece's agreement with each of two analysts. Older runs lack them,
    /// and so do pieces with one analysis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub peer: Option<PiecePeer>,
    /// The counts behind the piece's offer delay shares, for each of `DELAY_LAYERS`, when measured.
    /// Older runs lack them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offer_delays: Option<Vec<PieceDelays>>,
    /// The counts behind the piece's cadence and phrase figures, when measured. Older runs lack them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closure: Option<PieceClosure>,
    /// The piece's practical verdicts. Older runs lack them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub practical: Option<PracticalCounts>,
    /// The practical verdicts on the readings offered once settled. Older runs lack them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offered: Option<OfferedCounts>,
}

/// Counts behind the "both readings offered" rates of one piece,
/// for each of the first `MATCHED_FEATURES` features.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PieceCoverage {
    /// Frames where the two analyses disagree on the feature.
    pub disagreements: Vec<u64>,
    /// Those frames where both analyses' readings are offered.
    pub offered_both: Vec<u64>,
    /// The same with each layer offered on its own. Older runs lack it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<LayerCoverage>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunRecord {
    pub label: String,
    pub timestamp: u64,
    pub seconds: f64,
    pub settings: BTreeMap<String, f64>,
    pub weights: BTreeMap<String, f32>,
    /// The rule parameters set away from their defaults, by `<rule id>.<parameter name>`.
    /// Older runs lack them.
    #[serde(default)]
    pub params: BTreeMap<String, f64>,
    pub sets: Vec<SetRecord>,
    pub pieces: Vec<PieceRecord>,
}

/// Aggregates results for each named set (frame-weighted, as AugmentedNet does) and for all pieces.
pub fn summarize(results: &[PieceResult], set_names: &[String]) -> Vec<SetRecord> {
    let mut names: Vec<String> = set_names.to_vec();
    names.push("all".into());
    names.iter().map(|name| summarize_set(results, name)).filter(|s| s.pieces > 0).collect()
}

fn summarize_set(results: &[PieceResult], name: &str) -> SetRecord {
    let members: Vec<&PieceResult> =
        results.iter().filter(|r| name == "all" || r.sets.iter().any(|s| s == name)).collect();
    let mut accuracy = Accuracy::default();
    let mut agreement: Option<Agreement> = None;
    let mut delays: Option<OfferDelays> = None;
    let mut stability = Stability::default();
    let mut calibration: Option<Calibration> = None;
    let mut interpretive: Option<InterpretiveSpans> = None;
    let mut key_status = KeyStatusCounts::default();
    let mut surface = SurfaceCounts::default();
    let mut practical = PracticalCounts::default();
    let mut offered = OfferedCounts::default();
    for result in &members {
        surface.merge(&result.surface);
        offered.merge(&result.offered);
        practical.merge(&result.practical);
        stability.merge(&result.stability);
        key_status.merge(&result.key_status);
        if let Some(piece) = &result.calibration {
            calibration.get_or_insert_with(Calibration::default).merge(piece);
        }
        if let Some(piece) = &result.interpretive_spans {
            interpretive.get_or_insert_with(InterpretiveSpans::default).merge(piece);
        }
        if let Some(piece_delays) = &result.offer_delays {
            let merged = delays.get_or_insert_with(Default::default);
            merged.iter_mut().zip(piece_delays).for_each(|(set, piece)| set.merge(piece));
        }
        accuracy.merge(&result.accuracy);
        if let Some(piece_agreement) = &result.agreement {
            agreement.get_or_insert_with(Agreement::default).merge(piece_agreement);
        }
    }
    SetRecord {
        name: name.to_string(),
        pieces: members.len(),
        frames: accuracy.frames,
        rates: accuracy.rates(),
        mean_offered: Some(accuracy.mean_offered()),
        agreement: agreement.map(|a| summarize_agreement(&a, &members)),
        equivalence_credits: Some(credits_by_name(&accuracy)),
        offer_delays: delays
            .map(|d| d.iter().zip(DELAY_LAYERS).map(|(l, layer)| l.summary(layer.feature())).collect()),
        revision_window: quantiles(&members.iter().filter_map(|r| r.revision_window).collect::<Vec<_>>()),
        stability: Some(stability),
        calibration,
        interpretive_spans: interpretive,
        key_status: Some(key_status),
        surface: Some(surface),
        practical: Some(practical),
        practical_intervals: share_intervals(&members.iter().map(|r| &r.practical).collect::<Vec<_>>()),
        offered: Some(offered),
    }
}

/// Summarizes the agreement of a set's pieces, with each kind of departure's ratio
/// given an interval from resampling the pieces.
fn summarize_agreement(agreement: &Agreement, members: &[&PieceResult]) -> AgreementSummary {
    let mut summary = agreement.summary();
    let peers: Vec<&PeerCounts> = members.iter().filter_map(|r| Some(&r.agreement.as_ref()?.peer)).collect();
    if let Some(peer) = summary.peer.as_mut() {
        peer.set_ratio_intervals(&ratio_intervals(&peers));
    }
    summary
}

fn credits_by_name(accuracy: &Accuracy) -> BTreeMap<String, u64> {
    EQUIVALENCES.iter().zip(accuracy.credits).map(|(e, frames)| (e.name().to_string(), frames)).collect()
}

pub fn piece_records(results: &[PieceResult]) -> Vec<PieceRecord> {
    let record = |r: &PieceResult| PieceRecord {
        id: r.id.clone(),
        frames: r.accuracy.frames,
        rates: r.accuracy.rates(),
        seconds: r.seconds,
        coverage: r.agreement.as_ref().map(|a| PieceCoverage {
            disagreements: a.disagreements(),
            offered_both: a.offered_both.to_vec(),
            layers: Some(a.layers.clone()),
        }),
        surface: Some(r.surface.clone()),
        stability: Some(PieceStability::of(r)),
        peer: r.agreement.as_ref().and_then(|a| PiecePeer::of(&a.peer)),
        offer_delays: r.offer_delays.as_ref().map(|d| d.iter().map(PieceDelays::of).collect()),
        closure: r.closure,
        practical: Some(r.practical.clone()),
        offered: Some(r.offered.clone()),
    };
    results.iter().map(record).collect()
}

/// Prints accuracy by set, with differences from a previous run and AugmentedNet's reference where known.
/// The last column is the mean number of readings offered per frame, against which "offered" is read.
pub fn print_accuracy(sets: &[SetRecord], previous: Option<&RunRecord>) {
    let header = format!("{}{:>10}", header(&FEATURES), "n offered");
    println!("\n{:<28} {:>6} {:>8}  {header}", "accuracy (%)", "pieces", "frames");
    for set in sets {
        let row = format!("{}{}", percentages(&set.rates), count(set.mean_offered));
        println!("{:<28} {:>6} {:>8}  {row}", set.name, set.pieces, set.frames);
        if let Some(old) = previous.and_then(|p| p.sets.iter().find(|s| s.name == set.name)) {
            let change = format!(
                "{}{}",
                differences(&set.rates, &old.rates),
                count_difference(set.mean_offered, old.mean_offered)
            );
            println!("{:<28} {:>6} {:>8}  {change}", "  change vs previous", "", "");
        }
        if let Some((_, reference)) = AUGMENTEDNET_REFERENCE.iter().find(|(n, _)| *n == set.name) {
            println!("{:<28} {:>6} {:>8}  {}", "  AugmentedNet (published)", "", "", percentages(reference));
        }
    }
}

/// Prints the expert-agreement metrics for sets that have pieces with several analyses.
pub fn print_agreement(sets: &[SetRecord]) {
    for set in sets {
        let Some(summary) = &set.agreement else {
            continue;
        };
        println!(
            "\nexpert agreement: {} (mean offered readings per frame: {:.2})",
            set.name, summary.mean_offered
        );
        println!("{:<46} {}", "", header(&agreement_features()));
        let now = summary.now_consensus_rate.as_deref().unwrap_or_default();
        let gap = summary.gap_to_analysts().unwrap_or_default();
        let rows: [(&str, &[f64]); 7] = [
            ("experts agree", &summary.analyst_agreement),
            ("target: a third expert gives their label", &summary.target_consensus_rate),
            ("gap: points below the experts' agreement", &gap),
            ("ranked first matches where they agree", &summary.consensus_rate),
            ("ranked first at the time matches where they agree", now),
            ("disagreements: both readings offered", &summary.disagreement_coverage),
            ("disagreements: ranked first matches either", &summary.disagreement_top_matches_either),
        ];
        for (name, values) in rows {
            println!("{name:<46} {}", percentages(values));
        }
        print_layers("offered by layer, at the time", summary.layers.as_ref());
        print_practice(summary.practice.as_ref());
        print_peer(summary.peer.as_ref());
    }
}

/// Prints the engine's agreement with each analyst beside the analysts' with each other,
/// under full and full eq, and how its departures under full eq compare with theirs.
fn print_peer(summary: Option<&PeerSummary>) {
    let Some(summary) = summary else {
        return;
    };
    for (measure, rates) in PEER_MEASURES.iter().zip(&summary.rates) {
        let title = format!("as a third expert, {measure}");
        println!(
            "{title:<40} experts {:.1}  engine with each {:.1} {:.1}  gap {:.1}  either {:.1}  all three {:.1} (if independent {:.1})",
            100.0 * rates.analysts,
            100.0 * rates.engine_first,
            100.0 * rates.engine_second,
            100.0 * rates.gap(),
            100.0 * rates.engine_either,
            100.0 * rates.all,
            100.0 * rates.all_if_independent(),
        );
    }
    println!(
        "{:<40} engine {:.1}  experts {:.1}  shared with the other expert {:.1}  beyond the experts' rates {:.1}",
        "departures under full eq",
        100.0 * summary.engine_departures(),
        100.0 * summary.analyst_departures(),
        100.0 * summary.shared_share(),
        100.0 * summary.excess_departures(),
    );
}

/// Prints how many of the frames where the analysts disagree under the other equivalences
/// bass practice, level of detail, the cadential six-four, the dominant, tonicization and pivot placement each explain.
fn print_practice(summary: Option<&PracticeSummary>) {
    let Some(summary) = summary else {
        return;
    };
    let explained: Vec<String> = summary
        .explained
        .iter()
        .map(|(name, frames)| format!("{name} {frames} ({:.1}%)", 100.0 * summary.share(name)))
        .collect();
    let title = format!("experts differ in {} frames, explained by", summary.disagreements);
    println!("{title:<40} {}", explained.join("  "));
}

/// Prints how often both readings are offered with each layer offered on its own,
/// and the mean number offered in each layer.
fn print_layers(title: &str, summary: Option<&LayerSummary>) {
    let Some(summary) = summary else {
        return;
    };
    let cells: Vec<String> = LAYERS
        .iter()
        .enumerate()
        .map(|(l, name)| {
            format!("{name} {:.1} (n {:.2})", 100.0 * summary.coverage[l], summary.mean_offered[l])
        })
        .collect();
    println!("{:<40} {}", format!("{title}: both offered"), cells.join("  "));
}

/// Prints, for each set, the median and 90th percentile of the revision window
/// and how often the key and chord change per bar.
pub fn print_listener(sets: &[SetRecord]) {
    println!(
        "\n{:<28} {:>9} {:>9}   changes per bar: key expert/at the time/at the end/settled, chord expert/at the time/at the end",
        "revision window (quarters)", "median", "90%"
    );
    for set in sets {
        let window = set
            .revision_window
            .as_ref()
            .map_or(String::new(), |q| format!("{:>9.1} {:>9.1}", q.values[2], q.values[4]));
        let changes = set.stability.map_or(String::new(), |s| per_bar(&s));
        println!("{:<28} {window:>19}   {changes}", set.name);
    }
}

fn per_bar(stability: &Stability) -> String {
    let bars = stability.bars.max(1) as f64;
    let rate = |count: u64| format!("{:.2}", count as f64 / bars);
    let (e, n, t) = (stability.expert, stability.now, stability.top);
    format!(
        "{}/{}/{}/{}  {}/{}/{}",
        rate(e.key),
        rate(n.key),
        rate(t.key),
        rate(stability.settled_key),
        rate(e.chord),
        rate(n.chord),
        rate(t.chord)
    )
}

/// Prints the CPU time summed over pieces for each part of the evaluation.
pub fn print_timing(results: &[PieceResult]) {
    let sum = |part: fn(&PieceResult) -> f64| results.iter().map(part).sum::<f64>();
    println!(
        "CPU seconds summed over pieces: search {:.2}, offering by layer {:.2}, offering settled {:.2}, whole evaluation {:.2}",
        sum(|r| r.timing.search),
        sum(|r| r.timing.layers),
        sum(|r| r.timing.settled),
        sum(|r| r.seconds)
    );
    let parts: SearchTiming = results.iter().map(|r| &r.timing.search_parts).sum();
    let [chord, key, shared] = parts.shares().map(|share| 100.0 * share);
    println!(
        "search by layer: chord {:.2} ({chord:.0}%), key {:.2} ({key:.0}%), shared {:.2} ({shared:.0}%)",
        parts.chord, parts.key, parts.shared
    );
    let slices = results.iter().map(|r| r.slices).sum::<usize>().max(1) as f64;
    let (hypotheses, chord_hypotheses) =
        (sum(|r| r.timing.hypotheses as f64), sum(|r| r.timing.chord_hypotheses as f64));
    println!(
        "search kept per slice: {:.1} key hypotheses, {:.1} chord hypotheses",
        hypotheses / slices,
        chord_hypotheses / slices
    );
}

/// Prints, for each set,
/// the share of frames that each equivalence credits under the equivalents measure
/// but the exact measure does not.
pub fn print_equivalence_credits(sets: &[SetRecord]) {
    let names: Vec<&str> = EQUIVALENCES.iter().map(|e| e.name()).collect();
    println!("\n{:<28} {}{:>9}", "full eq credits (% of frames)", header(&names), "total");
    for set in sets {
        let Some(credits) = &set.equivalence_credits else {
            continue;
        };
        let shares: Vec<f64> =
            names.iter().map(|n| *credits.get(*n).unwrap_or(&0) as f64 / set.frames.max(1) as f64).collect();
        println!("{:<28} {}{}", set.name, percentages(&shares), percentages(&[shares.iter().sum()]));
    }
}

fn header(features: &[&str]) -> String {
    features.iter().map(|f| format!("{f:>9}")).collect()
}

fn percentages(values: &[f64]) -> String {
    values.iter().map(|v| format!("{:>9.1}", v * 100.0)).collect()
}

/// Formats each change in percentage points, leaving blank the features the old run lacks.
fn differences(values: &[f64], old: &[f64]) -> String {
    let difference = |(i, v): (usize, &f64)| match old.get(i) {
        Some(o) => format!("{:>+9.3}", (v - o) * 100.0),
        None => format!("{:>9}", ""),
    };
    values.iter().enumerate().map(difference).collect()
}

fn count(value: Option<f64>) -> String {
    value.map_or(format!("{:>10}", ""), |v| format!("{v:>10.2}"))
}

fn count_difference(value: Option<f64>, old: Option<f64>) -> String {
    match (value, old) {
        (Some(v), Some(o)) => format!("{:>+10.2}", v - o),
        _ => format!("{:>10}", ""),
    }
}

pub fn save(record: &RunRecord, path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let text = serde_json::to_string_pretty(record).map_err(|e| e.to_string())?;
    std::fs::write(path, text).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn load(path: &Path) -> Result<RunRecord, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn count_difference_is_blank_for_an_old_run_without_the_count() {
        assert_eq!(count_difference(Some(2.5), None), format!("{:>10}", ""));
    }

    #[test]
    fn set_records_without_mean_offered_still_load() {
        let json = r#"{"name": "tune", "pieces": 1, "frames": 8, "rates": [0.5], "agreement": null}"#;
        let record: SetRecord = serde_json::from_str(json).unwrap();
        assert_eq!(record.mean_offered, None);
    }

    #[test]
    fn set_records_without_equivalence_credits_still_load() {
        let json = r#"{"name": "tune", "pieces": 1, "frames": 8, "rates": [0.5], "agreement": null}"#;
        let record: SetRecord = serde_json::from_str(json).unwrap();
        assert_eq!(record.equivalence_credits, None);
    }

    #[test]
    fn set_records_without_key_status_still_load() {
        let json = r#"{"name": "tune", "pieces": 1, "frames": 8, "rates": [0.5], "agreement": null}"#;
        let record: SetRecord = serde_json::from_str(json).unwrap();
        assert_eq!(record.key_status, None);
    }

    #[test]
    fn differences_leave_features_missing_from_the_old_run_blank() {
        assert_eq!(differences(&[0.5, 0.25], &[0.4]), format!("{:>9}{:>9}", "+10.000", ""));
    }
}
