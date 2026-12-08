//! Renders the figures by which a change to the engine is judged, gathered in one place.

use super::markdown_accuracy::rate;
use super::markdown_blocks::named;
use super::markdown_table::{percent, share, table};
use crate::bench::practical_counts::by_category;
use crate::bench::report::SetRecord;

/// The positions in `FEATURES` of full and of full with the equivalences;
/// full has the same position among the agreement features.
const FULL: usize = 5;
const FULL_EQ: usize = 11;

const INTRODUCTION: &str = "## Figures that judge a change

A change to the engine is kept or rejected mainly by these figures, as [Keeping a change](docs/measures.md#keeping-a-change) in docs/measures.md explains. Most of the checks compare the final reading with the main expert's labels alone, because a change is judged by how it moves the reading against one fixed analysis, piece by piece, and the second analyses are kept as an independent check. One check reads the unexplained share of the categories above.
";

const COVERAGE_INTRODUCTION: &str = "The coverage check reads, on `agreement-tune`, the percentage of the frames where the two experts give different keys (or chords, or full labels) on which the engine offers both of theirs (**both offered**); higher is better. Keys and chords are offered on their own, up to four of each (**by layer**), and full labels as a list of up to four whole readings (the **joint list**), as [Keys and chords offered on their own](#keys-and-chords-offered-on-their-own) explains. **Per frame** is the mean number offered in that list, since offering more makes the figure easier to raise.
";

pub fn render_summary(sets: &[SetRecord]) -> String {
    [INTRODUCTION.to_string(), tune_table(sets), coverage_body(sets)].join("\n")
}

fn tune_table(sets: &[SetRecord]) -> String {
    let Some(tune) = named(sets, &["tune"], |s| &s.name).into_iter().next() else {
        return String::new();
    };
    let row = |check: &str, figure: &str, value: String| vec![check.to_string(), figure.to_string(), value];
    let mut rows = vec![
        row("Accuracy", "the final reading matches the main expert's label exactly", rate(tune, FULL)),
        row(
            "Not a convention",
            "the final reading matches the main expert's label, or writes it differently",
            rate(tune, FULL_EQ),
        ),
    ];
    if let Some(counts) = &tune.practical {
        let unexplained = share(by_category(&counts.any)[3], counts.frames);
        rows.push(row("Nothing made unexplained", "the final reading is unexplained", unexplained));
    }
    table(&["check", "figure on `tune`", "%"], &rows)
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
