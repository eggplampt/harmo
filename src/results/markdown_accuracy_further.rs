//! Renders the further measures of the test split and of `tune`:
//! the chord, numeral given key, the offered readings and the readings at the time.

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
    "key at the time",
    "full at the time",
    "full eq at the time",
    "pieces",
    "frames",
];

const INTRODUCTION: &str = "These figures separate the chord from the key, and score the readings the engine offers and its readings at the time, as it listens. AugmentedNet reports nothing comparable. Each column is a percentage of frames, where higher is better, except **per frame**, **pieces** and **frames**, which are counts.
- **Chord:** the expert's root, quality and inversion, whatever the key.
- **Numeral given key:** full, counting only the frames where the key is right, so it measures the Roman numeral alone.
- **Offered:** the expert's full label is among the readings the engine offers. **Per frame** is how many it offers on average.
- **Key at the time, full at the time:** key and full for the reading at the time, rather than the final reading. The difference between full and full at the time shows how much the engine relies on later music to revise earlier labels. **Full eq at the time** is full at the time with equivalent labels counted as right.
- **Pieces** and **frames** give the size of each collection.
";

pub fn render_further(test: &[&SetRecord], tune: &[&SetRecord]) -> String {
    let body = format!(
        "{INTRODUCTION}\n**The test pieces**\n\n{}\n**`tune`**\n\n{}",
        further_table(test),
        further_table(tune)
    );
    subsection("Chords, offered readings and the readings at the time", &body)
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
