//! Renders the measurement of phrase endings: how the endings placed by the phrase reader compare with
//! the phrase endings that analysts and notation mark, beside the cadence arrivals alone.

use super::markdown_blocks::{details, subsection};
use super::markdown_table::{share, table};
use crate::bench::cadence_match::CADENCE_TOLERANCE;
use crate::bench::phrase_match::{PHRASE_ROWS, PhraseCounts};
use crate::bench::phrase_summary::{PhraseGroup, row_names};

const INTRODUCTION: &str = "A phrase is a stretch of music that reads as one musical thought, usually a few bars long, and most phrases close with a cadence. A **phrase reader** places phrase endings in the engine's readings: it weighs, at each note of the melody, whether a cadence arrives there, whether a fermata is written there, how long a gap follows the note, and how long and how placed in the bar the phrases would be. Like the cadence detector, it changes no other figure. [Phrase endings](docs/measures.md#phrase-endings) in docs/measures.md gives the details.
";

const DEFINITIONS: &str = "The reader's judgments are the `phrase.*` rules that `harmo rules` lists with their sources, after Temperley's phrase-structure preference rules (2001, ch. 3) and the textbook definition of a phrase as a musical idea closed by a cadence:
- **Cadences:** a cadence detected in the reading favors an ending on its final chord.
- **Gaps:** a long note or a rest in the melody (the first voice of the first part: a chorale's soprano, a pianist's right hand, a quartet's first violin) favors an ending on that note, and a short note disfavors one. The gap is measured against the mean time between notes so far, and heard no further than two quarter notes ahead.
- **Length and parallelism:** phrases about four bars of 4/4 long are favored, and successive phrases that begin at the same point in the bar.
- **Fermatas:** a fermata favors an ending on the chord under it.
- The last note of a piece always ends a phrase.

The reader finds the best division into phrases left to right. **At the time**, an ending is kept when, two quarter notes after it, the best division heard so far ends a phrase there; the **final reading** is the best division of the whole piece, from the cadences of the final reading.

The labels are the fermatas of Bach's chorales, the phrase marks of TAVERN's first analyst, and the phrase endings that DCML's annotators mark in the Mozart sonatas (MPS) and in 15 BPS first movements. Since the chorale labels are their fermatas, the reader without fermatas is the fair measure there.
";

/// Renders the subsection from the corpus groups of the phrase summary.
pub fn render_phrases(groups: &[PhraseGroup]) -> String {
    let note = format!(
        "A placed ending matches a labeled one within {CADENCE_TOLERANCE} quarter note, paired one to one, the closest first. **Precision** is the share of placed endings that match a label and **recall** the share of labels matched; higher is better for both. **F1** is their harmonic mean, which is high only when both are. The table compares the reader, with and without fermatas, with a baseline that takes every detected cadence's arrival as a phrase ending, in the readings at the time:\n"
    );
    let ablation_note = "Each row adds a kind of evidence to the reader, beginning from the detected cadences alone (with the last note of the piece); figures are for the readings at the time, then for the final reading.\n";
    let body = format!(
        "{INTRODUCTION}\n{}\n{note}\n{}\n{}",
        details("How the reader works and where the labels come from", DEFINITIONS),
        main_table(groups),
        details("What each kind of evidence adds", &format!("{ablation_note}\n{}", ablation_table(groups)))
    );
    subsection("Phrase endings", &body)
}

/// The rows of the main table: the baseline, the reader without fermatas and the full reader.
const MAIN_ROWS: [(usize, &str); 3] =
    [(0, "cadence arrivals"), (PHRASE_ROWS - 2, "reader without fermatas"), (PHRASE_ROWS - 1, "reader")];

fn main_table(groups: &[PhraseGroup]) -> String {
    let mut header = vec!["corpus", "labels"];
    header.extend(MAIN_ROWS.iter().map(|&(_, name)| name));
    let row = |group: &PhraseGroup| {
        let cells = MAIN_ROWS.iter().map(|&(index, _)| summary(&group.now[index]));
        [format!("{} ({} pieces)", group.name, group.pieces), group.now[0].labels.to_string()]
            .into_iter()
            .chain(cells)
            .collect()
    };
    table(&header, &groups.iter().map(row).collect::<Vec<_>>())
}

/// Precision, recall and F1, as one cell.
fn summary(counts: &PhraseCounts) -> String {
    let rate = |a: u64, b: u64| if b == 0 { 0.0 } else { 100.0 * a as f64 / b as f64 };
    let (precision, recall) = (rate(counts.matched, counts.detections), rate(counts.matched, counts.labels));
    let f1 = if precision + recall == 0.0 { 0.0 } else { 2.0 * precision * recall / (precision + recall) };
    format!("P {precision:.1}, R {recall:.1}, F1 {f1:.1}")
}

fn ablation_table(groups: &[PhraseGroup]) -> String {
    let header = [
        "corpus",
        "evidence",
        "labels",
        "placed, at the time",
        "precision, at the time",
        "recall, at the time",
        "placed, final reading",
        "precision, final reading",
        "recall, final reading",
    ];
    let row = |group: &PhraseGroup, index: usize, name: &str| {
        let corpus =
            if index == 0 { format!("{} ({} pieces)", group.name, group.pieces) } else { String::new() };
        let labels = if index == 0 { group.now[0].labels.to_string() } else { String::new() };
        [corpus, name.to_string(), labels]
            .into_iter()
            .chain(cells(&group.now[index]))
            .chain(cells(&group.top[index]))
            .collect()
    };
    let rows: Vec<Vec<String>> = groups
        .iter()
        .flat_map(|group| {
            row_names().into_iter().enumerate().map(move |(index, name)| row(group, index, name))
        })
        .collect();
    table(&header, &rows)
}

fn cells(counts: &PhraseCounts) -> [String; 3] {
    [
        counts.detections.to_string(),
        share(counts.matched, counts.detections),
        share(counts.matched, counts.labels),
    ]
}
