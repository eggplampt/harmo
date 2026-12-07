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

const INTRODUCTION: &str = "These figures separate the chord from the key, and score the readings the engine offers and the readings it holds while it listens. AugmentedNet reports nothing comparable. Each column is a percentage of frames, where higher is better, except **per frame**, **pieces** and **frames**, which are counts.
- **Chord:** the expert's root, quality and inversion, whatever the key.
- **Numeral given key:** full, counting only the frames where the key is right, so it measures the Roman numeral alone.
- **Offered:** the expert's full label is among the readings the engine offers. **Per frame** is how many it offers on average.
- **Key now, full now:** key and full for the reading held at the moment, rather than the top reading. The gap between full and full now shows how much the engine relies on later music to revise earlier labels. **Full eq now** is full now with equivalent labels counted as right.
- **Pieces** and **frames** give the size of each collection.
";

pub fn render_further(test: &[&SetRecord], tune: &[&SetRecord]) -> String {
    let body = format!(
        "{INTRODUCTION}\n**The test pieces**\n\n{}\n**`tune`**\n\n{}",
        further_table(test),
        further_table(tune)
    );
    subsection("Chords, offered readings and the readings held at the moment", &body)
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
