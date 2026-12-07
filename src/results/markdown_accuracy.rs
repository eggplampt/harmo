//! Renders the accuracy section: the test split and `tune`, the further measures, and what full eq counts.

use super::markdown_accuracy_further::render_further;
use super::markdown_blocks::subsection;
use super::markdown_corrections::render_corrections;
use super::markdown_equivalents::EQUIVALENTS_DEFINITION;
use super::markdown_table::{percent, table};
use super::set_names::{family, row_name};
use crate::bench::report::{AUGMENTEDNET_REFERENCE, SetRecord};

const FEATURE_HEADER: [&str; 8] =
    ["corpus", "key", "degree", "quality", "inversion", "root", "full", "full eq"];
const TEST_INTRODUCTION: &str = "Each figure is the percentage of frames on which the engine's top reading matches the expert's label in that respect. **Full** is the full reading, key and Roman numeral together, right only when the other five are; AugmentedNet calls it Roman numeral accuracy. **Full eq** also counts notational equivalents of the expert's label as right, as defined below. AugmentedNet's published figures are in brackets; it publishes none for MPS, for the test split as a whole, or for full eq.

Each of the engine's labels is one chord in one key, so a label that is right is right on every feature at once. AugmentedNet predicts each feature separately, so its features tend to be right more often one at a time, but less often all together.
";

const TUNE_INTRODUCTION: &str = "`tune` holds every piece outside the test split, including When in Rome categories outside AugmentedNet, such as early choral music and lieder. The engine is refined on it, so these are the figures that judge a change.
";

/// Renders the accuracy tables of the test split and of `tune`, the further measures and what full eq counts.
/// The test split's table has the note on its corrected labels, with the figures on the uncorrected labels
/// when they were measured.
pub fn render_accuracy(sets: &[SetRecord], uncorrected: Option<&[SetRecord]>) -> String {
    let (test, tune) = (family(sets, "anet-test", |s| &s.name), family(sets, "tune", |s| &s.name));
    let test_body =
        format!("{TEST_INTRODUCTION}\n{}\n{}", feature_table(&test), render_corrections(uncorrected));
    let sections = [
        "## Accuracy\n".to_string(),
        subsection("On the test split, beside AugmentedNet", &test_body),
        subsection("On `tune`", &format!("{TUNE_INTRODUCTION}\n{}", feature_table(&tune))),
        render_further(&test, &tune),
        subsection("What full eq counts as right", EQUIVALENTS_DEFINITION),
    ];
    sections.join("\n")
}

pub(super) fn feature_table(sets: &[&SetRecord]) -> String {
    let row = |set: &&SetRecord| {
        let reference = AUGMENTEDNET_REFERENCE.iter().find(|(name, _)| *name == set.name).map(|(_, r)| r);
        let cell = |i: usize| match reference {
            Some(reference) => format!("{} ({})", rate(set, i), percent(reference[i])),
            None => rate(set, i),
        };
        std::iter::once(row_name(&set.name)).chain((0..6).map(cell)).chain([rate(set, 11)]).collect()
    };
    table(&FEATURE_HEADER, &sets.iter().map(row).collect::<Vec<_>>())
}

/// Formats the rate of feature `index`, leaving it blank where the record lacks it.
pub(super) fn rate(set: &SetRecord, index: usize) -> String {
    set.rates.get(index).map_or(String::new(), |r| percent(*r))
}
