//! Renders the readings at the time that the final reading corrects or makes wrong,
//! with labels compared exactly and with labels written differently counted as right, and the kinds of the frames that change between them.

use super::markdown_table::{share, table};
use super::set_names::row_name;
use crate::diagnose::flow_shape;
use crate::diagnose::flows::Flows;
use crate::diagnose::report_text_flows::largest;
use crate::diagnose::summary::SetDiagnosis;
use std::collections::BTreeMap;

/// How many error kinds the table of kinds lists.
const KIND_LIMIT: usize = 8;

const NOTE: &str = "The reading at the time against the final reading, frame by frame, each compared with the main expert's label exactly, or with labels written differently counted as right: right in both; **corrected later**, wrong at the time and right in the final reading; **made wrong later**, right at the time and wrong in the final reading; and wrong in both, as percentages of the frames the main expert labels. It is for reports only: no check uses it.";

const KINDS_NOTE: &str = "The frames made wrong later, by the error kind of the final reading (as in **Where the errors are**), and the frames corrected later, by the error kind of the reading at the time, with labels compared exactly, as percentages of all labelled frames. The second table splits them by how the wrong reading differs: in the right key, only the inversion or another chord; in another key, the expert's next key too early, the expert's previous key too late, the expert's key before and after a short key area that the reading misses, or another key.";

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
            [row("exact", &set.flows.full), row("written differently counts", &set.flows.full_eq)]
        })
        .collect();
    let header = ["set", "measure", "right in both", "corrected later", "made wrong later", "wrong in both"];
    format!("{NOTE}\n\n{}", table(&header, &rows))
}

/// Renders the spoiled and corrected frames of one set by error kind and by how the reading differs.
pub fn render_flow_kinds(set: &SetDiagnosis) -> String {
    let flows = &set.flows;
    let kinds = side_by_side(set, (&flows.spoiled_kinds, &flows.corrected_kinds), KIND_LIMIT);
    let shapes = side_by_side(set, (&flows.spoiled_shapes, &flows.corrected_shapes), usize::MAX);
    let header = ["made wrong later: kind", "%", "corrected later: kind", "%"];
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
            [shown(name).to_string(), format!("{:.2}", 100.0 * *frames as f64 / set.frames.max(1) as f64)]
        })
    };
    let rows = spoiled.len().max(corrected.len()).min(limit);
    (0..rows).map(|at| [cell(spoiled.get(at)), cell(corrected.get(at))].concat()).collect()
}

/// Names a way that a reading differs from the expert's as readers see it; the names in JSON output stay as they are.
fn shown(name: &str) -> &str {
    match name {
        flow_shape::ONLY_INVERSION => "right key, only the inversion differs",
        flow_shape::ANOTHER_CHORD => "right key, another chord",
        flow_shape::BOTH_SIDES => "key: the expert's key before and after a short key area, which is missed",
        flow_shape::NEXT_EARLY => "key: the expert's next key, too early",
        flow_shape::PREVIOUS_LATE => "key: the expert's previous key, too late",
        other => other,
    }
}
