//! Sorts the frames of the reading ranked first at the end by how its figure stands against the main expert's.

use super::frames::LabelRuns;
use super::metrics::is_exact_match;
use super::probe_figures_reading::harmony_of;
use crate::theory::label::Label;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FigureClass {
    /// The reading ranked first at the end has the expert's label.
    Right,
    /// The same harmony, another figure, and the expert changes figure inside the first-ranked reading's label.
    ExpertChanges,
    /// The same harmony, another figure, and the reading ranked first at the end changes figure inside the expert's label.
    EngineChanges,
    /// The same harmony, another figure, and each changes figure inside the other's label.
    BothChange,
    /// The same harmony, another figure, and neither changes figure inside the other's label.
    OneFigureEach,
    /// Another key, applied key, root or triad.
    OtherHarmony,
}

impl FigureClass {
    pub fn name(self) -> &'static str {
        match self {
            FigureClass::Right => "right now",
            FigureClass::ExpertChanges => "expert changes figure inside the engine's label",
            FigureClass::EngineChanges => "engine changes figure inside the expert's label",
            FigureClass::BothChange => "both change figure inside the other's label",
            FigureClass::OneFigureEach => "one figure each, and they differ",
            FigureClass::OtherHarmony => "another harmony",
        }
    }
}

/// Classes each frame that both the expert and the reading ranked first at the end label.
pub fn figure_classes(expert: &[Option<Label>], top: &[Option<Label>]) -> Vec<Option<FigureClass>> {
    let (expert_runs, top_runs) = (LabelRuns::new(expert), LabelRuns::new(top));
    let classify = |frame: usize| {
        let (truth, reading) = (expert[frame]?, top[frame]?);
        if is_exact_match(&reading, &truth) {
            return Some(FigureClass::Right);
        }
        if harmony_of(&reading) != harmony_of(&truth) {
            return Some(FigureClass::OtherHarmony);
        }
        let expert_changes = changes_figure(expert, top_runs.span_at(frame), &truth);
        let engine_changes = changes_figure(top, expert_runs.span_at(frame), &reading);
        Some(match (expert_changes, engine_changes) {
            (true, true) => FigureClass::BothChange,
            (true, false) => FigureClass::ExpertChanges,
            (false, true) => FigureClass::EngineChanges,
            (false, false) => FigureClass::OneFigureEach,
        })
    };
    (0..expert.len()).map(classify).collect()
}

/// Reports whether the labels give the harmony of `label` another figure somewhere in the span.
fn changes_figure(labels: &[Option<Label>], (start, end): (usize, usize), label: &Label) -> bool {
    let other_figure = |l: &Label| {
        harmony_of(l) == harmony_of(label) && (l.quality, l.inversion) != (label.quality, label.inversion)
    };
    labels[start..end].iter().flatten().any(other_figure)
}
