//! The practical verdict on one layer of a label: its chord alone, judged as `practical::key`
//! judges its key alone.

use crate::bench::practical::chord::{ChordPlace, ChordVerdict, chord_verdict};
use crate::bench::practical::{Category, ExpertRuns, ReadingRuns};
use crate::differences::key::split::is_identical_chord;

/// Returns the category of the chord alone of the reading's label at the place, or `None` where the expert
/// gives no label: right where it is the expert's chord, whatever the key; written differently where the equivalences
/// credits the label; defensible where it stands in one of the defensible relations of `practical::chord`,
/// whatever the key; and unexplained otherwise or where the reading gives no label.
pub fn chord_category(expert: &ExpertRuns, judged: &ReadingRuns, place: &ChordPlace) -> Option<Category> {
    let frame = place.frame;
    let truth = expert.view.labels.get(frame).copied().flatten()?;
    let Some(label) = judged.reading.labels[frame] else {
        return Some(Category::Unexplained);
    };
    if is_identical_chord(&label, &truth) {
        return Some(Category::Right);
    }
    if expert.view.credit_in(judged.reading, frame).is_some() {
        return Some(Category::Rewritten);
    }
    let spans = [judged.runs.span_at(frame), expert.runs.span_at(frame)];
    Some(match chord_verdict(&truth, &label, place, spans) {
        ChordVerdict::Same => Category::Right,
        ChordVerdict::Unexplained => Category::Unexplained,
        _ => Category::Defensible,
    })
}

#[cfg(test)]
#[path = "layers_tests.rs"]
mod tests;
