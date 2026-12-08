//! Renders the comparison with published systems: the test pieces beside AugmentedNet, scored as it is scored,
//! and the exact figures by part on `tune` that the checks read, collapsed under Details.

use super::markdown_corrections::render_corrections;
use super::markdown_table::{percent, table};
use super::set_names::{family, row_name};
use crate::bench::report::{AUGMENTEDNET_REFERENCE, SetRecord};

const FEATURE_HEADER: [&str; 7] = ["collection", "key", "degree", "quality", "inversion", "root", "full"];

const INTRODUCTION: &str = "## For comparison with published systems

AugmentedNet, a neural network trained for the same task (Nápoles López, Gotham and Fujinaga 2021), reports how often its single reading matches one expert's label exactly, so this table scores the engine's final reading the same way: a label written differently or defensible counts as wrong here, and the other readings offered count for nothing. AugmentedNet scores the label in five parts: the **key**; the **degree**, the step of the scale that the chord is built on, with the chord it is applied to, such as the /V of V7/V; the **quality**; the **inversion**; and the **root**, the note the chord is built on. **Full** is right only when all five are. Each figure is the percentage of frames on which the part matches the main expert's, and AugmentedNet's published figure for the same pieces is in brackets after the engine's. It publishes none for MPS or for the test pieces as a whole.

Each of the engine's labels names one chord in one key, so a label that is right is right in every part at once. AugmentedNet predicts each part separately, so its parts tend to be right more often one at a time, but less often all together.
";

/// Renders the test pieces beside AugmentedNet, with the note on their corrected labels and the figures on the
/// uncorrected labels when they were measured.
pub fn render_accuracy(sets: &[SetRecord], uncorrected: Option<&[SetRecord]>) -> String {
    let test = family(sets, "anet-test", |s| &s.name);
    format!("{INTRODUCTION}\n{}\n{}", feature_table(&test), render_corrections(uncorrected))
}

pub(super) fn feature_table(sets: &[&SetRecord]) -> String {
    let row = |set: &&SetRecord| {
        let reference = AUGMENTEDNET_REFERENCE.iter().find(|(name, _)| *name == set.name).map(|(_, r)| r);
        let cell = |i: usize| match reference {
            Some(reference) => format!("{} ({})", rate(set, i), percent(reference[i])),
            None => rate(set, i),
        };
        std::iter::once(row_name(&set.name)).chain((0..6).map(cell)).collect()
    };
    table(&FEATURE_HEADER, &sets.iter().map(row).collect::<Vec<_>>())
}

/// Renders the exact figures by part on the collections of `tune`, as the checks of a change read them.
pub fn render_parts_on_tune(sets: &[SetRecord]) -> String {
    let note = "The final reading against the main expert's labels, compared exactly, on each collection of `tune`: the key, the chord, the **numeral given key** (full, counting only the frames whose key is right, so that it measures the Roman numeral alone) and full. The checks of a change read these: a change to the chord layer can show in the chord and the numeral given key while full stays flat, because full also needs the key ([Keeping a change](docs/measures.md#keeping-a-change)).";
    let row = |set: &&SetRecord| {
        let mut cells = vec![row_name(&set.name)];
        cells.extend([0, 6, 7, 5].map(|i| rate(set, i)));
        cells.extend([set.pieces.to_string(), set.frames.to_string()]);
        cells
    };
    let header = ["collection", "key", "chord", "numeral given key", "full", "pieces", "frames"];
    let rows: Vec<Vec<String>> = family(sets, "tune", |s| &s.name).iter().map(row).collect();
    format!("{note}\n\n{}", table(&header, &rows))
}

/// Formats the rate of feature `index`, leaving it blank where the record lacks it.
pub(super) fn rate(set: &SetRecord, index: usize) -> String {
    set.rates.get(index).map_or(String::new(), |r| percent(*r))
}
