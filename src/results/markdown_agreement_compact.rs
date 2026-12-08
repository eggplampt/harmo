//! Renders the compact agreement table of a set: key, chord, full and full eq,
//! with the keys and chords offered by layer and the numerals offered on the joint list.

use super::markdown_agreement::set_title;
use super::markdown_table::{percent, table};
use crate::bench::layer_coverage::LayerSummary;
use crate::bench::metrics::AgreementSummary;
use crate::bench::report::SetRecord;

/// The positions in the agreement features of key, chord, full and full eq.
const COLUMNS: [usize; 4] = [0, 6, 5, 7];
const HEADER: [&str; 5] = ["", "key", "chord", "full", "full eq"];

/// Renders the set's compact table under its name, or nothing if it has no pieces with two analyses.
pub fn render_compact(set: &SetRecord) -> Option<String> {
    let summary = set.agreement.as_ref()?;
    Some(format!("**{}**\n\n{}", set_title(&set.name), table(&HEADER, &rows(summary))))
}

fn rows(summary: &AgreementSummary) -> Vec<Vec<String>> {
    let columns = |values: &[f64]| COLUMNS.map(|i| values.get(i).map_or(String::new(), |v| percent(*v)));
    let target = |i: usize| {
        format!("{} ({})", percent(summary.consensus_rate[i]), percent(summary.target_consensus_rate[i]))
    };
    let now = summary.now_consensus_rate.as_deref().unwrap_or_default();
    vec![
        labelled("Analysts agree", columns(&summary.analyst_agreement)),
        labelled("Top reading gives their common reading (target)", COLUMNS.map(target)),
        labelled("Gap to the analysts' agreement", columns(&summary.gap_to_analysts().unwrap_or_default())),
        labelled("Reading held at the moment matches them", columns(now)),
        labelled("Both offered where they differ", both_offered(summary)),
        labelled("Readings offered per frame", offered_per_frame(summary)),
    ]
}

fn labelled(label: &str, cells: [String; 4]) -> Vec<String> {
    std::iter::once(label.to_string()).chain(cells).collect()
}

/// Gives the keys and chords offered by layer, and full and full eq offered on the joint list.
fn both_offered(summary: &AgreementSummary) -> [String; 4] {
    let layer = |i: usize| summary.layers.as_ref().map_or(String::new(), |l| percent(l.coverage[i]));
    let joint = |i: usize| percent(summary.disagreement_coverage[i]);
    [layer(0), layer(1), joint(COLUMNS[2]), joint(COLUMNS[3])]
}

/// Gives the mean number of keys and chords offered by layer, and of whole readings on the joint list.
fn offered_per_frame(summary: &AgreementSummary) -> [String; 4] {
    let layer =
        |i: usize| summary.layers.as_ref().map_or(String::new(), |l: &LayerSummary| count(l.mean_offered[i]));
    [layer(0), layer(1), count(summary.mean_offered), String::new()]
}

fn count(value: f64) -> String {
    format!("{value:.2}")
}
