//! Renders the measurement of cadence detection: how the cadences named in the key layer's readings
//! compare with the cadences and phrase endings that analysts label.

use super::markdown_blocks::subsection;
use super::markdown_table::{share, table};
use crate::bench::cadence_labels::CadenceSource;
use crate::bench::cadence_match::{CADENCE_TOLERANCE, CadenceCounts};
use crate::bench::cadence_summary::CadenceGroup;
use crate::cadence::CadenceKind;

const INTRODUCTION: &str = "## Cadences

The engine does not yet use cadences. A **cadence detector** reads the key layer's readings after the search and names the cadences they imply, by the `cadence.*` rules that `harmo rules` lists with their sources. A root-position dominant that resolves to a root-position tonic makes an authentic cadence, perfect when the tonic degree is the highest note and imperfect otherwise, unless the dominant came straight from a root-position tonic, which it then only prolongs. A dominant that moves to the submediant instead makes a deceptive cadence, and a root-position dominant triad that, in what has been heard, neither resolves nor gains a seventh makes a half cadence. The final chord must fall on a strong beat or on a stronger beat than the chord before it, and no cadence is heard in the first two bars of a piece or within two bars of the last one. The detector names no evaded or plagal cadences, and it changes no reading or figure elsewhere in this document.

It reads the readings held at each moment, as **key now** does: at each slice, the best hypothesis of the beam two quarter notes later. Each detected cadence has the moment its final chord arrives, a type and the key it confirms.

The labels come from three kinds of source:
- **DCML's cadence labels**, which follow Caplin's definitions: in the main analyses of Mozart's piano sonatas (MPS), and in DCML's analyses of 15 of the BPS first movements, which are not the analyses the rest of this document scores.
- **Phrase endings** without a type: the fermatas of Bach's chorales and the phrase marks of TAVERN's first analyst. A phrase ending usually closes with a cadence, though not always.
- **No labels** for the Well-Tempered Clavier, whose fugues are contrapuntal: there the table gives only how often the detector names a cadence.
";

/// Renders the section from the corpus groups of the cadence summary.
pub fn render_cadences(groups: &[CadenceGroup]) -> String {
    let dcml = combined(groups, CadenceSource::Dcml);
    let match_note = format!(
        "A detected cadence matches a label when its final chord arrives within {CADENCE_TOLERANCE} quarter note of the labeled chord's onset. Detections and labels are paired one to one, the closest first. **Precision** is the share of detected cadences of a type that match a label of that type, and **recall** the share of labels of a type that a detection of that type matches. On DCML's labels (MPS and BPS together):\n"
    );
    let corpus_note = "By corpus. Against phrase endings, precision is the share of detected cadences at a phrase ending and recall the share of phrase endings with a detected cadence, of any type. **False** counts the detected cadences that match no label. **Key agrees** is the share of matched cadences whose key is the analyst's key at the label: the key that the chord tonicizes, if any, or else its key.\n";
    let reading_note = "The top reading, traced back from the end of the piece, against the readings held at the moment, on DCML's labels:\n";
    [
        INTRODUCTION.to_string(),
        subsection("Precision and recall by type", &format!("{match_note}\n{}", type_table(&dcml.now))),
        subsection("Which type is detected for each labeled type", &confusion_body(&dcml.now)),
        subsection("By corpus and texture", &format!("{corpus_note}\n{}", corpus_table(groups))),
        subsection(
            "Held at the moment and top reading",
            &format!("{reading_note}\n{}", reading_table(&dcml)),
        ),
    ]
    .join("\n")
}

/// Sums the groups whose labels come from `source`.
fn combined(groups: &[CadenceGroup], source: CadenceSource) -> CadenceGroup {
    let mut sum = CadenceGroup { source: Some(source), ..CadenceGroup::default() };
    for group in groups.iter().filter(|g| g.source == Some(source)) {
        sum.pieces += group.pieces;
        sum.bars += group.bars;
        sum.now.merge(&group.now);
        sum.top.merge(&group.top);
    }
    sum
}

fn type_table(counts: &CadenceCounts) -> String {
    let header = ["type", "labels", "detected", "matched", "precision", "recall"];
    let row = |kind: CadenceKind| {
        let k = kind as usize;
        let (labels, detected, matched) = (counts.labels[k], counts.detections[k], counts.confusion[k][k]);
        let cells = [labels, detected, matched].map(|n| n.to_string());
        let precision = if detected == 0 { String::new() } else { share(matched, detected) };
        std::iter::once(kind.abbreviation().to_string())
            .chain(cells)
            .chain([precision, share(matched, labels)])
            .collect()
    };
    let mut rows: Vec<Vec<String>> = CadenceKind::ALL.into_iter().map(row).collect();
    let (labels, detected, matched) = (total(&counts.labels), total(&counts.detections), matched_any(counts));
    let cells = [labels, detected, matched].map(|n| n.to_string());
    rows.push(
        std::iter::once("any type".to_string())
            .chain(cells)
            .chain([share(matched, detected), share(matched, labels)])
            .collect(),
    );
    table(&header, &rows)
}

fn confusion_body(counts: &CadenceCounts) -> String {
    let note = "Rows are the labeled types and columns the detected types, on DCML's labels; **none** counts the labels that no detection matches, and the last row the detections that match no label.\n";
    let detected = [CadenceKind::Pac, CadenceKind::Iac, CadenceKind::Half, CadenceKind::Deceptive];
    let mut header = vec!["labeled"];
    header.extend(detected.map(|k| k.abbreviation()));
    header.push("none");
    let row = |kind: CadenceKind| {
        let found = detected.map(|d| counts.confusion[kind as usize][d as usize]);
        let missed = counts.labels[kind as usize] - found.iter().sum::<u64>();
        let cells = found.into_iter().chain([missed]).map(|n| n.to_string());
        std::iter::once(kind.abbreviation().to_string()).chain(cells).collect()
    };
    let mut rows: Vec<Vec<String>> = CadenceKind::ALL.into_iter().map(row).collect();
    let unmatched = detected.map(|d| unmatched_of(counts, d).to_string());
    rows.push(std::iter::once("no label".to_string()).chain(unmatched).chain([String::new()]).collect());
    format!("{note}\n{}", table(&header, &rows))
}

fn corpus_table(groups: &[CadenceGroup]) -> String {
    let header = [
        "corpus",
        "labels",
        "pieces",
        "bars",
        "labels per 100 bars",
        "detected per 100 bars",
        "precision",
        "recall",
        "false per 100 bars",
        "key agrees",
    ];
    let row = |group: &CadenceGroup| {
        let counts = &group.now;
        let (labels, detected, matched) =
            (total(&counts.labels) + counts.phrase_ends, total(&counts.detections), matched_any(counts));
        let per_100_bars = |n: u64| format!("{:.1}", 100.0 * n as f64 / group.bars.max(1) as f64);
        let has_labels = group.source.is_some();
        let when = |text: String| if has_labels { text } else { String::new() };
        vec![
            group.name.clone(),
            source_name(group.source).to_string(),
            group.pieces.to_string(),
            group.bars.to_string(),
            when(per_100_bars(labels)),
            per_100_bars(detected),
            when(share(matched, detected)),
            when(share(matched, labels)),
            when(per_100_bars(counts.unmatched_detections())),
            when(share(counts.key_agreements, counts.keyed_pairs)),
        ]
    };
    table(&header, &groups.iter().map(row).collect::<Vec<_>>())
}

fn reading_table(dcml: &CadenceGroup) -> String {
    let header = ["reading", "detected", "precision, any type", "recall, any type", "key agrees"];
    let row = |(name, counts): (&str, &CadenceCounts)| {
        let (labels, detected, matched) =
            (total(&counts.labels), total(&counts.detections), matched_any(counts));
        let cells = [
            share(matched, detected),
            share(matched, labels),
            share(counts.key_agreements, counts.keyed_pairs),
        ];
        [name.to_string(), detected.to_string()].into_iter().chain(cells).collect()
    };
    table(&header, &[row(("held at the moment", &dcml.now)), row(("top", &dcml.top))])
}

fn source_name(source: Option<CadenceSource>) -> &'static str {
    match source {
        Some(CadenceSource::Dcml) => "DCML cadences",
        Some(CadenceSource::PhraseEnds) => "phrase endings",
        None => "none",
    }
}

fn total(counts: &[u64]) -> u64 {
    counts.iter().sum()
}

fn matched_any(counts: &CadenceCounts) -> u64 {
    counts.confusion.iter().flatten().sum::<u64>() + total(&counts.phrase_ends_found)
}

/// Detections of a type that match no label.
fn unmatched_of(counts: &CadenceCounts, kind: CadenceKind) -> u64 {
    let matched: u64 = counts.confusion.iter().map(|row| row[kind as usize]).sum::<u64>()
        + counts.phrase_ends_found[kind as usize];
    counts.detections[kind as usize] - matched
}
