//! Renders the further measures of the test split and of `tune`:
//! the chord, numeral given key, the offered readings and the readings held at the moment.

use super::markdown_accuracy::rate;
use super::markdown_blocks::subsection;
use super::markdown_table::table;
use super::set_names::row_name;
use crate::bench::report::SetRecord;

const HEADER: [&str; 10] = [
    "corpus",
    "chord",
    "numeral given key",
    "offered",
    "per frame",
    "key now",
    "full now",
    "full eq now",
    "pieces",
    "frames",
];

const INTRODUCTION: &str = "AugmentedNet publishes nothing comparable to these.
- **Chord:** the expert's root, quality and inversion, whatever the key.
- **Numeral given key:** full, counting only the frames where the key is right, so it measures the Roman numeral alone.
- **Offered:** the expert's full is among the readings the engine offers. **Per frame** is how many it offers on average.
- **Key now, full now:** key and full for the reading the engine holds two quarter notes after each moment, rather than after hearing the whole piece. The gap between full and full now shows how much the engine relies on later music to revise earlier labels. **Full eq now** is full now with notational equivalents counted as right.
";

pub fn render_further(test: &[&SetRecord], tune: &[&SetRecord]) -> String {
    let body = format!(
        "{INTRODUCTION}\n**The test split**\n\n{}\n**`tune`**\n\n{}",
        further_table(test),
        further_table(tune)
    );
    subsection("Chord, offered readings and the readings held at the moment", &body)
}

fn further_table(sets: &[&SetRecord]) -> String {
    let row = |set: &&SetRecord| {
        let offered = set.mean_offered.map_or("".to_string(), |m| format!("{m:.1}"));
        let (pieces, frames) = (set.pieces.to_string(), set.frames.to_string());
        let mut cells = vec![row_name(&set.name), rate(set, 6), rate(set, 7), rate(set, 8), offered];
        cells.extend([rate(set, 9), rate(set, 10), rate(set, 12), pieces, frames]);
        cells
    };
    table(&HEADER, &sets.iter().map(row).collect::<Vec<_>>())
}
