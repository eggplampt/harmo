//! Renders the accuracy section: the test split beside AugmentedNet, `tune`, and the further measures.

use super::markdown_accuracy_further::render_further;
use super::markdown_blocks::subsection;
use super::markdown_corrections::render_corrections;
use super::markdown_table::{percent, table};
use super::set_names::{family, row_name};
use crate::bench::report::{AUGMENTEDNET_REFERENCE, SetRecord};

const FEATURE_HEADER: [&str; 9] =
    ["corpus", "key", "degree", "quality", "inversion", "root", "full", "full eq", "key eq"];

const INTRODUCTION: &str = "## Accuracy against one expert

These tables score the engine's final reading against one expert analysis of each piece, as AugmentedNet is scored. Each figure is the percentage of frames on which the final reading matches the expert's label in that part, so higher is better.
";

const TEST_INTRODUCTION: &str = "AugmentedNet's published figure for the same pieces is in brackets after the engine's. It publishes none for MPS, for the test pieces as a whole, or for full eq and key eq.

Each of the engine's labels names one chord in one key, so a label that is right is right in every part at once. AugmentedNet predicts each part separately, so its parts tend to be right more often one at a time, but less often all together.
";

const TUNE_INTRODUCTION: &str = "`tune` holds every piece outside the test pieces, including When in Rome collections that AugmentedNet does not use, such as early choral music and lieder. The engine is developed on these pieces, so these are the figures by which a change to the engine is judged.
";

/// Renders the accuracy tables of the test split and of `tune`, and the further measures.
/// The test split's table has the note on its corrected labels, with the figures on the uncorrected labels
/// when they were measured.
pub fn render_accuracy(sets: &[SetRecord], uncorrected: Option<&[SetRecord]>) -> String {
    let (test, tune) = (family(sets, "anet-test", |s| &s.name), family(sets, "tune", |s| &s.name));
    let test_body =
        format!("{TEST_INTRODUCTION}\n{}\n{}", feature_table(&test), render_corrections(uncorrected));
    let sections = [
        INTRODUCTION.to_string(),
        subsection("The test pieces, beside AugmentedNet", &test_body),
        subsection(
            "`tune`, the pieces the engine is developed on",
            &format!("{TUNE_INTRODUCTION}\n{}", feature_table(&tune)),
        ),
        render_further(&test, &tune),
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
        std::iter::once(row_name(&set.name))
            .chain((0..6).map(cell))
            .chain([rate(set, 11), rate(set, 13)])
            .collect()
    };
    table(&FEATURE_HEADER, &sets.iter().map(row).collect::<Vec<_>>())
}

/// Formats the rate of feature `index`, leaving it blank where the record lacks it.
pub(super) fn rate(set: &SetRecord, index: usize) -> String {
    set.rates.get(index).map_or(String::new(), |r| percent(*r))
}
