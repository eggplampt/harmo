//! Renders the measurement of cadence detection: how the cadences named in the key layer's readings
//! compare with the cadences and phrase endings that analysts label.

use super::markdown_blocks::{details, subsection};
use super::markdown_closure::render_closure;
use super::markdown_table::{share, table};
use crate::bench::cadence_labels::CadenceSource;
use crate::bench::cadence_match::{CADENCE_TOLERANCE, CadenceCounts};
use crate::bench::cadence_summary::CadenceGroup;
use crate::bench::closure_intervals::ClosureTable;
use crate::cadence::CadenceKind;

const INTRODUCTION: &str = "## Cadences

A cadence is the chord progression that closes a phrase, such as a dominant chord resolving to the tonic. The engine does not yet use cadences, but a **cadence detector** names the cadences that the engine's readings imply, and this section measures how well they match the cadences and phrase endings that experts label. The detector changes no reading or figure elsewhere in this document. Tables name the types of cadence by their usual abbreviations: **PAC**, a perfect authentic cadence; **IAC**, an imperfect authentic cadence; **HC**, a half cadence; **DC**, a deceptive cadence; **EC**, an evaded cadence; and **PC**, a plagal cadence. Unless a table says otherwise, its figures are for the cadences of the readings at the time. [Cadence detection](docs/measures.md#cadence-detection) in docs/measures.md gives the details.
";

const DEFINITIONS: &str = "The detector reads the key layer's readings after the search and names the cadences they imply, by the `cadence.*` rules that `harmo rules` lists with their sources. A root-position dominant that resolves to a root-position tonic makes an authentic cadence, perfect when the tonic degree is the highest note and imperfect otherwise, unless the dominant came straight from a root-position tonic, which it then only prolongs, or from a chord of another key. The tonic may arrive in the bass under suspensions, and the melody may reach the tonic triad through an appoggiatura or suspension; the note it resolves to then decides. A dominant that moves to the submediant instead makes a deceptive cadence. A root-position dominant triad makes a half cadence where it first sounds if, in what has been heard, it neither gains a seventh nor resolves to a tonic that could itself close a cadence; a tonic on a weaker beat than the dominant begins the next phrase instead, unless the dominant only decorates a tonic just before it. The final chord must fall on a strong beat or on a stronger beat than the chord before it (for an authentic or deceptive cadence, a beat as strong as the dominant's will do). No cadence is heard in the first two bars of a piece or within two bars of the last one, except that a perfect authentic cadence replaces an imperfect or deceptive one heard within those bars, and an authentic cadence a deceptive one. The detector names no evaded or plagal cadences.

It reads the readings at the time, as **key at the time** does: at each slice, the best hypothesis of the beam two quarter notes later. Where a table says so, it reads the final reading instead. Each detected cadence has the moment its final chord arrives, a type and the key it confirms.

The labels come from three kinds of source:
- **DCML's cadence labels**, which follow Caplin's definitions: in the main analyses of Mozart's piano sonatas (MPS), and in DCML's analyses of 15 of the BPS first movements, which are not the analyses the rest of this document scores.
- **Phrase endings** without a type: the fermatas of Bach's chorales and the phrase marks of TAVERN's first analyst. A phrase ending usually closes with a cadence, though not always.
- **No labels** for the Well-Tempered Clavier, whose fugues are contrapuntal: there the table gives only how often the detector names a cadence.
";

/// Renders the section from the corpus groups of the cadence summary.
pub fn render_cadences(groups: &[CadenceGroup], closure: &[ClosureTable]) -> String {
    let dcml = combined(groups, CadenceSource::Dcml);
    let match_note = format!(
        "A detected cadence matches a label when its final chord arrives within {CADENCE_TOLERANCE} quarter note of the labeled chord's onset. Detections and labels are paired one to one, the closest first. **Precision** is the share of detected cadences of a type that match a label of that type, and **recall** the share of labels of a type that a detection of that type matches; higher is better for both. On DCML's labels (MPS and BPS together):\n"
    );
    let corpus_note = "This table gives the same measures for each corpus, against DCML's cadence labels where there are some and against phrase endings otherwise. Against phrase endings, precision is the share of detected cadences at a phrase ending and recall the share of phrase endings with a detected cadence, of any type. **False** counts the detected cadences that match no label. **Key agrees** is the share of matched cadences whose key is the expert's key at the label: the key that the chord tonicizes, if any, or else its key.\n";
    let reading_note = "This table compares the cadences detected in the readings at the time with those detected in the final reading, on DCML's labels:\n";
    [
        format!(
            "{INTRODUCTION}\n{}",
            details("How the detector works and where the labels come from", DEFINITIONS)
        ),
        render_closure(closure),
        subsection("Precision and recall by type", &format!("{match_note}\n{}", type_table(&dcml.now))),
        subsection("Which type is detected for each labeled type", &confusion_body(&dcml.now)),
        subsection("By corpus and texture", &format!("{corpus_note}\n{}", corpus_table(groups))),
        subsection(
            "Cadences at the time and in the final reading",
            &format!("{reading_note}\n{}", reading_table(&dcml)),
        ),
        subsection("Cadence readings offered", &offered_body(&dcml)),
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
        sum.offered.merge(&group.offered);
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
    let note = "This table shows which type the detector names for each type of labeled cadence. Rows are the labeled types and columns the detected types, on DCML's labels; **none** counts the labels that no detection matches, and the last row the detections that match no label.\n";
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
    table(&header, &[row(("at the time", &dcml.now)), row(("final reading", &dcml.top))])
}

fn offered_body(dcml: &CadenceGroup) -> String {
    let readings = dcml.offered.readings as f64 / dcml.offered.arrivals.max(1) as f64;
    let note = format!(
        "Where the rules cannot decide, a cadence of the final reading comes with alternatives, as offered readings do. Its own key reading may be heard another way: a root-position dominant that goes on to its tonic may instead have ended a phrase with a half cadence, the tonic beginning the next phrase, and the rules rank that half cadence second. Other hypotheses of the beam may also imply another cadence, or none, for the same arrival, ranked by how far their scores fall below the best. This table gives the recall of each labeled type, on DCML's labels, when a label counts as found if the final reading's cadence or one of its alternatives has its type and arrives within {CADENCE_TOLERANCE} quarter note of it. The final reading's cadences carry {readings:.2} readings each on average, counting their own and no cadence.\n"
    );
    let header = [
        "type",
        "labels",
        "final reading",
        "with its own alternatives",
        "with the alternatives of other hypotheses too",
    ];
    let row = |kind: CadenceKind| {
        let k = kind as usize;
        let labels = dcml.top.labels[k];
        let cells = [
            share(dcml.top.confusion[k][k], labels),
            share(dcml.offered.offered_within[k], labels),
            share(dcml.offered.offered[k], labels),
        ];
        [kind.abbreviation().to_string(), labels.to_string()].into_iter().chain(cells).collect()
    };
    let rows: Vec<Vec<String>> =
        CadenceKind::ALL.into_iter().filter(|&k| dcml.top.labels[k as usize] > 0).map(row).collect();
    format!("{note}\n{}", table(&header, &rows))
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
