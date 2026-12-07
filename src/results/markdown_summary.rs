//! Renders the summary: the figures by which a change to the engine is judged.

use super::markdown_accuracy::rate;
use super::markdown_blocks::{named, subsection};
use super::markdown_table::{percent, table};
use super::set_names::{family, row_name};
use crate::bench::report::{AUGMENTEDNET_REFERENCE, SetRecord};

/// The positions in `FEATURES` of full and full eq.
const FULL: usize = 5;
const FULL_EQ: usize = 11;

const INTRODUCTION: &str = "## Summary

These are the figures by which a change is judged (docs/measures.md, Keeping a change). Changes against an earlier run, with the largest fall in any corpus, come from `harmo bench --compare RUN.json`, since they need a second run.
";

const TUNE_INTRODUCTION: &str = "**Full** is the share of frames on which the top reading, key and Roman numeral together, is the expert's. **Full eq** also counts notational equivalents of the expert's label as right.
";

const COVERAGE_INTRODUCTION: &str = "On `agreement-tune`, the share of the frames where the two analysts differ in a layer on which the engine offers both their readings. Keys and chords are offered one layer at a time (by layer); full is offered as whole readings (the joint list). **Per frame** is the mean number offered in that list.
";

const TEST_INTRODUCTION: &str =
    "AugmentedNet publishes no full-reading figure for MPS or for the test split as a whole, and nothing comparable to full eq.
";

pub fn render_summary(sets: &[SetRecord]) -> String {
    let sections = [
        INTRODUCTION.to_string(),
        subsection("Accuracy on `tune`", &format!("{TUNE_INTRODUCTION}\n{}", tune_table(sets))),
        subsection("Both readings offered where the analysts differ", &coverage_body(sets)),
        subsection("Accuracy on the test split, beside AugmentedNet", &test_body(sets)),
    ];
    sections.join("\n")
}

fn tune_table(sets: &[SetRecord]) -> String {
    let row = |set: &&SetRecord| vec![row_name(&set.name), rate(set, FULL), rate(set, FULL_EQ)];
    table(
        &["set", "full", "full eq"],
        &named(sets, &["tune"], |s| &s.name).iter().map(row).collect::<Vec<_>>(),
    )
}

fn coverage_body(sets: &[SetRecord]) -> String {
    let rows = named(sets, &["agreement-tune"], |s| &s.name).first().map_or(vec![], |s| coverage_rows(s));
    format!("{COVERAGE_INTRODUCTION}\n{}", table(&["layer", "list", "both offered", "per frame"], &rows))
}

fn coverage_rows(set: &SetRecord) -> Vec<Vec<String>> {
    let Some(agreement) = &set.agreement else {
        return vec![];
    };
    let row = |layer: &str, list: &str, rate: f64, offered: f64| {
        vec![layer.to_string(), list.to_string(), percent(rate), format!("{offered:.2}")]
    };
    let mut rows: Vec<Vec<String>> = agreement.layers.as_ref().map_or(vec![], |layers| {
        let layer = |i: usize, name: &str| row(name, "by layer", layers.coverage[i], layers.mean_offered[i]);
        vec![layer(0, "key"), layer(1, "chord")]
    });
    rows.push(row("full", "joint list", agreement.disagreement_coverage[FULL], agreement.mean_offered));
    rows
}

fn test_body(sets: &[SetRecord]) -> String {
    let row = |set: &&SetRecord| {
        let reference = AUGMENTEDNET_REFERENCE.iter().find(|(name, _)| *name == set.name);
        let published = reference.map_or(String::new(), |(_, r)| percent(r[FULL]));
        vec![row_name(&set.name), rate(set, FULL), published, rate(set, FULL_EQ)]
    };
    let rows: Vec<Vec<String>> = family(sets, "anet-test", |s| &s.name).iter().map(row).collect();
    format!("{TEST_INTRODUCTION}\n{}", table(&["corpus", "full", "AugmentedNet's full", "full eq"], &rows))
}
