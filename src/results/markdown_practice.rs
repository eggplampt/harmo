//! Renders how much of two analysts' disagreement four of full eq's equivalences explain.

use super::markdown_table::{share, table};
use crate::bench::equivalence::EXPLAINED_EQUIVALENCES;
use crate::bench::report::SetRecord;

const INTRODUCTION: &str = "Four of the equivalences record choices on which analysts differ in practice rather than in how they write a label. **Bass** (bass practice) counts a chord's inversion as right when one label takes the lowest chord tone sounding under the chord and the other the chord tone struck at its start. **Detail** (level of detail) counts a brief chord between two statements of another chord as right whether it is labelled or left inside the chord it embellishes. **Six-four** (the cadential six-four) counts I64 and V as the same where a tonic six-four over the dominant in the bass resolves to V over the same bass. **Dominant** counts V or V7 and a leading-tone chord of the same key as the same where one analysis labels them in succession, two spellings of one dominant. All four apply between two analysts as well, so they raise the target too. The table shows, on pieces with two analyses, the frames where the analysts differ under every other equivalence, and the share of those that each of the four explains, a frame going to the first that explains it.
";

/// Renders, for each set with two analyses, the share of the analysts' disagreement each of the four equivalences explains.
pub fn render_practice_explained(sets: &[SetRecord]) -> String {
    let mut header = vec!["set", "frames where the analysts differ"];
    header.extend(EXPLAINED_EQUIVALENCES.iter().map(|e| e.name()));
    let row = |set: &SetRecord| {
        let practice = set.agreement.as_ref()?.practice.as_ref().filter(|p| p.disagreements > 0)?;
        let mut cells = vec![format!("`{}`", set.name), practice.disagreements.to_string()];
        let explained = |name: &str| practice.explained.get(name).copied().unwrap_or(0);
        cells.extend(
            EXPLAINED_EQUIVALENCES.iter().map(|e| share(explained(e.name()), practice.disagreements)),
        );
        Some(cells)
    };
    let rows: Vec<Vec<String>> = sets.iter().filter_map(row).collect();
    format!("{INTRODUCTION}\n{}", table(&header, &rows))
}
