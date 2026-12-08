//! Renders what later listening corrects and spoils: the reading held at the moment against the
//! top reading, under full and full eq, and the kinds of the frames that change between them.

use super::markdown_table::{share, table};
use super::set_names::row_name;
use crate::diagnose::flows::Flows;
use crate::diagnose::report_text_flows::largest;
use crate::diagnose::summary::SetDiagnosis;
use std::collections::BTreeMap;

/// How many error kinds the table of kinds lists.
const KIND_LIMIT: usize = 8;

const NOTE: &str = "The reading held at the moment (the one behind `full now`) against the top reading, frame by frame: right in both, wrong at the moment and right in the top reading (corrected), right at the moment and wrong in the top reading (spoiled), and wrong in both, as percentages of the frames the main analyst labels. It is report-only: no check uses it.";

const KINDS_NOTE: &str = "The spoiled frames by the `diagnose` error kind of the top reading, and the corrected frames by the error kind of the reading held at the moment, under full, as percentages of all labelled frames. The second table splits them by how the wrong reading differs: in the right key, only the inversion or another chord; in another key, the expert's next key taken early, the expert's previous key kept late, the key the expert has on both sides of a short area (the area is not taken), or another key.";

pub fn render_flows(sets: &[&SetDiagnosis]) -> String {
    let rows: Vec<Vec<String>> = sets
        .iter()
        .flat_map(|set| {
            let row = |measure: &str, flows: &Flows| {
                let cells = [flows.both_right, flows.corrected, flows.spoiled, flows.both_wrong];
                let mut row = vec![row_name(&set.name), measure.to_string()];
                row.extend(cells.iter().map(|&count| share(count, set.frames)));
                row
            };
            [row("full", &set.flows.full), row("full eq", &set.flows.full_eq)]
        })
        .collect();
    let header = ["set", "measure", "right in both", "corrected", "spoiled", "wrong in both"];
    format!("{NOTE}\n\n{}", table(&header, &rows))
}

/// Renders the spoiled and corrected frames of one set by error kind and by how the reading differs.
pub fn render_flow_kinds(set: &SetDiagnosis) -> String {
    let flows = &set.flows;
    let kinds = side_by_side(set, (&flows.spoiled_kinds, &flows.corrected_kinds), KIND_LIMIT);
    let shapes = side_by_side(set, (&flows.spoiled_shapes, &flows.corrected_shapes), usize::MAX);
    let header = ["spoiled: kind", "%", "corrected: kind", "%"];
    format!("{KINDS_NOTE}\n\n{}\n{}", table(&header, &kinds), table(&header, &shapes))
}

fn side_by_side(
    set: &SetDiagnosis,
    (spoiled, corrected): (&BTreeMap<String, u64>, &BTreeMap<String, u64>),
    limit: usize,
) -> Vec<Vec<String>> {
    let (spoiled, corrected) = (largest(spoiled), largest(corrected));
    let cell = |entry: Option<&(&str, u64)>| {
        entry.map_or([String::new(), String::new()], |(name, frames)| {
            [name.to_string(), format!("{:.2}", 100.0 * *frames as f64 / set.frames.max(1) as f64)]
        })
    };
    let rows = spoiled.len().max(corrected.len()).min(limit);
    (0..rows).map(|at| [cell(spoiled.get(at)), cell(corrected.get(at))].concat()).collect()
}
