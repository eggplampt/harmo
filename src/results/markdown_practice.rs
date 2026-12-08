//! Renders how much of two analysts' disagreement full eq's practice equivalences explain.

use super::markdown_table::{share, table};
use crate::bench::equivalence::PRACTICE_EQUIVALENCES;
use crate::bench::report::SetRecord;

const INTRODUCTION: &str = "Two of the equivalences record how analysts work rather than how they write a label. **Bass** (bass practice) counts a chord's inversion as right when one label takes the lowest chord tone sounding under the chord and the other the chord tone struck at its start. **Detail** (level of detail) counts a brief chord between two statements of another chord as right whether it is labelled or left inside the chord it embellishes. Both apply between two analysts as well, so they raise the target too. The table shows, on pieces with two analyses, the frames where the analysts differ under every other equivalence, and the share of those that each practice equivalence explains, a frame going to the first that explains it.
";

/// Renders, for each set with two analyses, the share of the analysts' disagreement each practice equivalence explains.
pub fn render_practice_explained(sets: &[SetRecord]) -> String {
    let mut header = vec!["set", "frames where the analysts differ"];
    header.extend(PRACTICE_EQUIVALENCES.iter().map(|e| e.name()));
    let row = |set: &SetRecord| {
        let practice = set.agreement.as_ref()?.practice.as_ref().filter(|p| p.disagreements > 0)?;
        let mut cells = vec![format!("`{}`", set.name), practice.disagreements.to_string()];
        let explained = |name: &str| practice.explained.get(name).copied().unwrap_or(0);
        cells
            .extend(PRACTICE_EQUIVALENCES.iter().map(|e| share(explained(e.name()), practice.disagreements)));
        Some(cells)
    };
    let rows: Vec<Vec<String>> = sets.iter().filter_map(row).collect();
    format!("{INTRODUCTION}\n{}", table(&header, &rows))
}
