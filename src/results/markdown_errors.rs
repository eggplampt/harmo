//! Renders where the engine's errors are, from the diagnosis of `tune` and `agreement-tune`.

use super::markdown_blocks::subsection;
use super::markdown_disagreements::render_disagreements;
use super::markdown_kinds::render_kinds;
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

To show what to improve, `harmo diagnose` sorts every frame on which the final reading's label is not exactly the main expert's, on `tune` and `agreement-tune`, into exactly one kind of error. It works from the label as written, against one expert, so that each kind names a concrete difference to look for in the scores; many of these frames are written differently or defensible in the categories above, and the **written differently** columns below say how many. The kinds:
- **Where the experts agree, or there is only one,** a wrong key is classed by how the engine's key relates to the expert's (its dominant, a fifth above; its subdominant, a fifth below; its relative or parallel key; or another), and as **sustained** when the two keys differ for at least two bars or **brief** otherwise. A key error is also classed as **expert tonicizes, engine modulates** where the expert writes an applied chord, such as V/V, and the engine reads the same music as a change into that chord's key, and the reverse. With the key right, the error is in the root (a third, fifth or step away), the function (whether the chord is read as applied to another chord of the key, acting as its dominant or leading-tone chord as V/V does, or as a chord of the key itself), the quality (a seventh added or missing) or the inversion.
- **Unproducible** labels are ones the engine cannot produce at all, whatever it hears, either as written or written differently, wherever it stands, such as I in G for TAVERN's I/V in C. **Timing** means the label is right but its change falls up to a quarter note away from the expert's.
- **Disagreement** frames are those where a piece's experts differ. They are set apart, since neither reading is wrong, and broken down at the end of this section.
";

const GROUPS_INTRODUCTION: &str = "This table gives the percentage of each set's frames lost to each group of errors, that is, frames on which the final reading differs from the main expert in that way, so lower is better. **No reading** counts frames on which the engine gives no label at all. With **matches**, the share on which the label is exactly the main expert's, each row adds up to 100. **Or written differently** adds the labels written differently, for comparison, and is not part of that sum.
";

const KINDS_INTRODUCTION: &str = "The same errors on `tune`, divided into finer kinds and ranked by the frames they lose, with the most common pairs of the expert's and the engine's labels for each.
";

pub fn render_errors(sets: &[SetDiagnosis]) -> String {
    let find = |name: &str| sets.iter().find(|s| s.name == name);
    let groups = format!("{GROUPS_INTRODUCTION}\n{}", groups_table(&ordered(sets)));
    let mut sections = vec![INTRODUCTION.to_string(), subsection("Frames lost, by group", &groups)];
    if let Some(tune) = find("tune") {
        let kinds = format!("{KINDS_INTRODUCTION}\n{}", render_kinds(tune));
        sections.push(subsection("Error kinds on `tune`, by frames lost", &kinds));
    }
    if let Some(agreement) = find("agreement-tune").filter(|s| !s.disagreements.is_empty()) {
        let title = "Where the experts of `agreement-tune` disagree, by class";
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
    let mut header = vec!["set", "frames", "matches", "or written differently"];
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
