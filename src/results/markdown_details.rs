//! Renders the Details section: every further table, each in its own collapsed block.

use super::markdown_accuracy::render_parts_on_tune;
use super::markdown_blocks::{collapse, details};
use super::markdown_calibration::render_calibration;
use super::markdown_chord_limit::render_chord_limit;
use super::markdown_disagreements::class_table;
use super::markdown_equivalents::render_equivalent_credits;
use super::markdown_errors::ordered;
use super::markdown_errors_examples::{render_examples, render_spans};
use super::markdown_flows::{render_flow_kinds, render_flows};
use super::markdown_key_split::render_key_split;
use super::markdown_kinds::{render_corpus_kinds, render_kinds, render_unproducible};
use super::markdown_listener::{
    render_open_spans, render_stability_by_corpus, render_window, render_window_by_corpus,
};
use super::markdown_practice::render_practice_explained;
use super::markdown_runtime::render_runtime;
use super::markdown_set_figures::{render_beam, render_key_dependence};
use super::markdown_surface::render_surface;
use super::record::ResultsRecord;
use super::set_names::family;
use crate::diagnose::summary::SetDiagnosis;

const INTRODUCTION: &str = "## Details

Further tables for diagnosing the engine in detail, each collapsed under its title and introduced by a short note. Most compare the final reading with the main expert's labels as written, as [Where the errors are](#where-the-errors-are) does.
";

/// Renders every block; `margins` are the offer margins of the joint list, the keys and the chords.
pub fn render_details(record: &ResultsRecord, margins: [f64; 3]) -> String {
    let mut blocks = vec![details(
        "Each part of the label against the main expert, on <code>tune</code>",
        &render_parts_on_tune(&record.accuracy),
    )];
    blocks.extend(diagnosis_blocks(&record.diagnoses));
    blocks.extend([
        render_surface(&record.accuracy),
        collapse(&render_calibration(&record.accuracy, margins)),
        collapse(&render_window(&record.accuracy)),
        collapse(&render_open_spans(&record.accuracy)),
        details("What each equivalence credits, by corpus", &render_equivalent_credits(&record.accuracy)),
        details(
            "How much of the experts' disagreement bass practice, level of detail, the cadential six-four, the dominant, tonicization and pivot placement explain",
            &render_practice_explained(&record.accuracy),
        ),
        details("The revision window, by corpus", &render_window_by_corpus(&record.accuracy)),
        details("Changes of key and chord, by corpus", &render_stability_by_corpus(&record.accuracy)),
        details("Search time by layer", &render_runtime(&record.runtime)),
        details("What the limit on chord hypotheses costs", &render_chord_limit(record)),
    ]);
    blocks.extend(diagnosed(&record.diagnoses).map(|s| details(&titled("Examples", s), &render_examples(s))));
    format!("{INTRODUCTION}\n{}", blocks.join("\n"))
}

/// Renders the blocks drawn from the diagnoses, apart from the examples.
fn diagnosis_blocks(sets: &[SetDiagnosis]) -> Vec<String> {
    let find = |name: &str| sets.iter().find(|s| s.name == name);
    let mut blocks = Vec::new();
    if let Some(tune) = find("tune") {
        blocks.push(details(
            "Key errors by kind of key difference, on <code>tune</code>",
            &render_key_split(sets),
        ));
        blocks.push(details(
            "Labels the engine cannot produce, on <code>tune</code>",
            &render_unproducible(tune),
        ));
    }
    blocks.extend(find("agreement-tune").map(|s| details(&titled("Error kinds", s), &render_kinds(s))));
    blocks.extend(find("tune").filter(|s| !s.disagreements.is_empty()).map(tune_classes));
    let corpora = family(sets, "tune", |s| &s.name);
    blocks.push(details(
        "The largest error kinds in each corpus of <code>tune</code>",
        &render_corpus_kinds(&corpora),
    ));
    blocks
        .push(details("Chord accuracy with the key right and wrong", &render_key_dependence(&ordered(sets))));
    blocks.extend(diagnosed(sets).map(|s| details(&titled("The longest wrong spans", s), &render_spans(s))));
    blocks.push(details("Chord changes and the beam", &render_beam(&ordered(sets))));
    blocks.push(details(
        "Readings at the time that the final reading corrects or makes wrong",
        &render_flows(&ordered(sets)),
    ));
    blocks.extend(diagnosed(sets).map(|s| {
        details(
            &titled("Readings at the time that the final reading corrects or makes wrong, by kind", s),
            &render_flow_kinds(s),
        )
    }));
    blocks
}

fn tune_classes(set: &SetDiagnosis) -> String {
    let note = "The disagreement classes of the pieces in `tune` with two analyses, as defined under **Where the errors are**.";
    details(&titled("Disagreement classes", set), &format!("{note}\n\n{}", class_table(set)))
}

/// Lists `tune` and `agreement-tune`, the sets diagnosed as a whole.
fn diagnosed(sets: &[SetDiagnosis]) -> impl Iterator<Item = &SetDiagnosis> {
    ["tune", "agreement-tune"].into_iter().filter_map(|name| sets.iter().find(|s| s.name == name))
}

/// Names a block after what it shows and the set it shows it for.
fn titled(what: &str, set: &SetDiagnosis) -> String {
    format!("{what} on <code>{}</code>", set.name)
}
