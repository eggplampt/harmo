//! Renders the precision, recall and F1 of cadences and phrase endings, by split and corpus, with intervals.

use super::markdown_blocks::subsection;
use super::markdown_table::table;
use crate::bench::bootstrap::Interval;
use crate::bench::cadence_match::CADENCE_TOLERANCE;
use crate::bench::closure_intervals::{ClosureTable, Figure, Reading, Row};

/// Renders the subsection from the tables of `closure_tables`.
pub fn render_closure(tables: &[ClosureTable]) -> String {
    let introduction = format!(
        "These are the figures to judge the cadences and phrase endings by. A detected cadence or phrase ending matches a label when it arrives within {CADENCE_TOLERANCE} quarter note of the labeled one; detections and labels are paired one to one, the closest first. **Precision** is the share of the engine's cadences (or endings) that match a label, **recall** the share of labels that the engine finds, and **F1** their harmonic mean, which is high only when both are. A cadence of a type matches only a label of that type; **any type** matches cadences whatever their types, and on the chorales and TAVERN, whose labels are phrase endings, it gives how many detected cadences fall at a phrase ending. The **top reading** is the one `harmo analyze` gives, traced back from the end of the piece; **held at the moment** is what the listener holds two quarter notes after each moment. Each figure has a 95% interval from resampling the corpus's pieces 1000 times, so that a corpus of few pieces shows how little it can tell.\n"
    );
    let mut body = introduction;
    for (split, note) in [
        ("tune", "On `tune`, the pieces the engine is developed on:\n"),
        ("test", "On `test`, the pieces held out:\n"),
    ] {
        let rows: Vec<Vec<String>> = tables.iter().filter(|t| t.split == split).flat_map(rows_of).collect();
        if !rows.is_empty() {
            body += &format!("\n{note}\n{}", table(&HEADER, &rows));
        }
    }
    body += "\n**Where two analysts mark phrase endings.** No corpus here has two independent analyses of cadences or phrases: DCML's cadence labels come from one annotator per piece, the chorales' labels are their fermatas, and When in Rome's second analyses of the Mozart sonatas and the chorales mark neither. TAVERN's two encoders both mark phrase endings, and the rows against analyst B and of analyst B against analyst A give them; but their marks coincide almost everywhere, as if both took one segmentation, so they show how the engine fares against a second copy of the labels rather than how often experts agree. There is therefore no measured target for these figures.\n";
    subsection("Precision, recall and F1, with intervals", &body)
}

const HEADER: [&str; 7] = [
    "corpus",
    "labels and figure",
    "labels",
    "top: precision",
    "top: recall",
    "top: F1",
    "held at the moment: F1",
];

/// One table row for each figure of the table, pairing its top reading with the reading held at the moment.
fn rows_of(table: &ClosureTable) -> Vec<Vec<String>> {
    let now = |figure: Figure| table.rows.iter().find(|r| r.figure == figure && r.reading == Reading::Now);
    let corpus = format!("{} ({} pieces)", table.corpus, table.pieces);
    table
        .rows
        .iter()
        .filter(|r| r.reading == Reading::Top)
        .map(|row: &Row| {
            let held = now(row.figure).map_or(String::new(), |r| cell(&r.rates[2]));
            vec![
                corpus.clone(),
                row.figure.name(),
                row.totals.labels.to_string(),
                cell(&row.rates[0]),
                cell(&row.rates[1]),
                cell(&row.rates[2]),
                held,
            ]
        })
        .collect()
}

fn cell(interval: &Interval) -> String {
    if interval.change.is_nan() {
        return String::new();
    }
    format!("{:.1} [{:.1}, {:.1}]", interval.change, interval.low, interval.high)
}
