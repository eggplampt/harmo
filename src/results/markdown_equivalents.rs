//! Renders how many frames each equivalence credits in each corpus, as written differently.

use super::markdown_table::{percent, share, table};
use super::set_names::{family, row_name};
use crate::bench::equivalence::EQUIVALENCES;
use crate::bench::report::SetRecord;

const CREDITS_INTRODUCTION: &str = "Each figure is the percentage of the set's frames on which the final reading's label is the main expert's written differently, by the equivalence that credits it. **Matches** is the share on which it is exactly the main expert's label, and **or written differently** adds every equivalence. A frame that several equivalences credit is given to the first in the order listed, and timing comes last, so it counts only frames that no other equivalence credits at the frame itself.
";

/// Renders how many frames each equivalence credits in each corpus of both splits.
pub fn render_equivalent_credits(sets: &[SetRecord]) -> String {
    let mut rows = family(sets, "anet-test", |s| &s.name);
    rows.extend(family(sets, "tune", |s| &s.name));
    let mut header = vec!["set", "matches", "or written differently"];
    header.extend(EQUIVALENCES.iter().map(|e| e.name()));
    let row = |set: &&SetRecord| {
        let credits = set.equivalence_credits.as_ref();
        let credited = |name: &str| credits.and_then(|c| c.get(name)).copied().unwrap_or(0);
        let rate = |index: usize| set.rates.get(index).map_or(String::new(), |r| percent(*r));
        let mut cells = vec![set_label(&set.name), rate(5), rate(11)];
        cells.extend(EQUIVALENCES.iter().map(|e| share(credited(e.name()), set.frames)));
        cells
    };
    format!("{CREDITS_INTRODUCTION}\n{}", table(&header, &rows.iter().map(row).collect::<Vec<_>>()))
}

/// Names a corpus row with its split, such as "WiR (test)", since the table lists both splits.
fn set_label(name: &str) -> String {
    if name == "tune" || name == "anet-test" {
        return row_name(name);
    }
    let split = if name.starts_with("anet-test") { "test" } else { "tune" };
    format!("{} ({split})", row_name(name))
}
