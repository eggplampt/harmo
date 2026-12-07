//! Renders the measurement of phrase endings: how the endings placed by the phrase reader compare with
//! the phrase endings that analysts and notation mark, beside the cadence arrivals alone.

use super::markdown_blocks::{details, subsection};
use super::markdown_table::{share, table};
use crate::bench::cadence_match::CADENCE_TOLERANCE;
use crate::bench::phrase_match::PhraseCounts;
use crate::bench::phrase_summary::{PhraseGroup, row_names};

const INTRODUCTION: &str = "A phrase is a stretch of music that reads as one musical thought, usually a few bars long, and most phrases close with a cadence. A **phrase reader** places phrase endings in the engine's readings: it weighs, at each note of the melody, whether a cadence arrives there, whether a fermata is written there, how long a gap follows the note, and how long and how placed in the bar the phrases would be. Like the cadence detector, it changes no other figure. [Phrase endings](docs/measures.md#phrase-endings) in docs/measures.md gives the details.
";

const DEFINITIONS: &str = "The reader's judgments are the `phrase.*` rules that `harmo rules` lists with their sources, after Temperley's phrase-structure preference rules (2001, ch. 3) and the textbook definition of a phrase as a musical idea closed by a cadence:
- **Cadences:** a cadence detected in the reading favors an ending on its final chord.
- **Gaps:** a long note or a rest in the melody, the highest voice, favors an ending on that note, and a short note disfavors one. The gap is measured against the mean time between notes so far, and heard no further than two quarter notes ahead.
- **Length and parallelism:** phrases about four bars of 4/4 long are favored, and successive phrases that begin at the same point in the bar.
- **Fermatas:** a fermata favors an ending on the chord under it.
- The last note of a piece always ends a phrase.

The reader finds the best division into phrases left to right. The **reading held at the moment** keeps an ending when, two quarter notes after it, the best division heard so far ends a phrase there; the **top reading** is the best division of the whole piece, from the cadences of the top reading.

The labels are the fermatas of Bach's chorales, the phrase marks of TAVERN's first analyst, and the phrase endings that DCML's annotators mark in the Mozart sonatas (MPS) and in 15 BPS first movements. Since the chorale labels are their fermatas, the rows without fermatas are the fair measure there.
";

/// Renders the subsection from the corpus groups of the phrase summary.
pub fn render_phrases(groups: &[PhraseGroup]) -> String {
    let note = format!(
        "A placed ending matches a labeled one within {CADENCE_TOLERANCE} quarter note, paired one to one, the closest first. **Precision** is the share of placed endings that match a label and **recall** the share of labels matched; higher is better for both. The first row takes every detected cadence's arrival as a phrase ending; each row below adds a kind of evidence to the reader. Figures are for the reading held at the moment, then the top reading:\n"
    );
    let body = format!(
        "{INTRODUCTION}\n{}\n{note}\n{}",
        details("How the reader works and where the labels come from", DEFINITIONS),
        groups_table(groups)
    );
    subsection("Phrase endings", &body)
}

fn groups_table(groups: &[PhraseGroup]) -> String {
    let header = [
        "corpus",
        "evidence",
        "labels",
        "placed",
        "precision",
        "recall",
        "placed, top",
        "precision, top",
        "recall, top",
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
