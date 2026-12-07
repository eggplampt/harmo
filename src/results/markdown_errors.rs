//! Renders where the engine's errors are, from the diagnosis of `tune` and `agreement-tune`.

use super::markdown_blocks::subsection;
use super::markdown_disagreements::render_disagreements;
use super::markdown_kinds::{render_kinds, render_unproducible};
use super::markdown_table::{share, table};
use super::set_names::{family, row_name};
use crate::diagnose::summary::SetDiagnosis;

/// Error groups in the order of the overview table.
const GROUPS: [&str; 9] = [
    "key",
    "root",
    "quality",
    "inversion",
    "function",
    "unproducible",
    "timing",
    "disagreement",
    "no reading",
];

const INTRODUCTION: &str = "## Where the errors are

These figures come from `diagnose` on `tune` and `agreement-tune`. Every frame that the top reading gets wrong is assigned exactly one error kind:
- **Where the analysts agree, or there is only one,** a wrong key is classed by how the two keys relate, and as sustained or brief. With the key right, the error is in the root (a third, fifth or step away), the function (applied or not), the quality (a seventh added or missing) or the inversion.
- **Unproducible** labels are ones the engine cannot produce at all, whatever it hears, either as written or as a label that full eq counts as the same wherever it stands, such as I in G for TAVERN's I/V in C. **Timing** means the label is right but its change falls up to a quarter note away from the expert's.
- **Disagreement** frames are those where a piece's analysts differ. They are set apart here and broken down further below.
";

const GROUPS_INTRODUCTION: &str = "Each figure is the percentage of the set's frames lost to that group of errors. Full is the share right, so a row adds up to 100 without the full eq column, which is the share right under the equivalents measure.
";

pub fn render_errors(sets: &[SetDiagnosis]) -> String {
    let find = |name: &str| sets.iter().find(|s| s.name == name);
    let groups = format!("{GROUPS_INTRODUCTION}\n{}", groups_table(&ordered(sets)));
    let mut sections = vec![INTRODUCTION.to_string(), subsection("Frames lost, by group", &groups)];
    if let Some(tune) = find("tune") {
        sections.push(subsection("Error kinds on `tune`, by frames lost", &render_kinds(tune)));
        sections.push(subsection("Labels the engine cannot produce, on `tune`", &render_unproducible(tune)));
    }
    if let Some(agreement) = find("agreement-tune").filter(|s| !s.disagreements.is_empty()) {
        let title = "Where the analysts of `agreement-tune` disagree, by class";
        sections.push(subsection(title, &render_disagreements(agreement)));
    }
    sections.join("\n")
}

/// Lists the subsets of `tune`, then `tune`, then the other sets.
pub(super) fn ordered(sets: &[SetDiagnosis]) -> Vec<&SetDiagnosis> {
    let mut ordered = family(sets, "tune", |s| &s.name);
    ordered.extend(sets.iter().filter(|s| s.name != "tune" && !s.name.starts_with("tune-")));
    ordered
}

fn groups_table(sets: &[&SetDiagnosis]) -> String {
    let mut header = vec!["set", "frames", "full", "full eq"];
    header.extend(GROUPS);
    let row = |set: &&SetDiagnosis| {
        let frames = |group: &str| set.groups.iter().find(|(g, _)| g == group).map_or(0, |(_, f)| *f);
        let (rn, rn_eq) = (share(set.correct, set.frames), share(set.equivalent, set.frames));
        let mut cells = vec![row_name(&set.name), set.frames.to_string(), rn, rn_eq];
        cells.extend(GROUPS.iter().map(|g| share(frames(g), set.frames)));
        cells
    };
    table(&header, &sets.iter().map(row).collect::<Vec<_>>())
}
