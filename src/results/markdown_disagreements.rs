//! Renders the classes of frames where the analysts disagree, and why readings are missing there.

use super::markdown_blocks::details;
use super::markdown_table::{share, table};
use crate::diagnose::summary::SetDiagnosis;
use crate::diagnose::tally_class::ClassTally;

const DISAGREEMENT_HEADER: [&str; 14] = [
    "class",
    "layer",
    "frames",
    "final reading matches either expert",
    "both offered",
    "missing: cannot produce",
    "missing: in the beam, not offered",
    "their mean rank",
    "their mean shortfall",
    "missing: pruned because the beam was full",
    "missing: pruned by the limit on chord hypotheses",
    "mean quarter notes until pruned",
    "missing: dropped when proposed",
    "missing: never in a hypothesis",
];

const DISAGREEMENT_SUMMARY: &str = "Frames where two experts differ are classed by what they differ on, such as one chord in different inversions, or a passage heard by one expert as a brief turn toward another key and by the other as a change of key. For each class, the table gives how often the final reading matches either expert, how often both experts' readings are offered (higher is better), and, for the readings that are not offered, where the engine lost them. **Frames** counts each pair of experts once. **Final reading matches either expert** is the percentage of the class's frames where the final reading matches either expert's whole reading.
";

const DISAGREEMENT_DEFINITIONS: &str = "Each class is judged on the **layer** where its analysts differ, as the engine offers readings (see the agreement tables):
- **key:** the two analysts' keys, among the keys offered by layer. These are \"different key, same chord\" and \"tonicization vs modulation\".
- **chord:** the two analysts' chords (root, quality and inversion, whatever the key), among the chords offered by layer. These are \"same chord, different inversion\", \"seventh vs triad\" and \"roots a third apart\".
- **joint list:** the two analysts' whole readings, among the readings of the joint list. These are \"applied vs diatonic\", where only the tonicization differs and only whole readings carry it; \"I64 vs V (cadential six-four)\", since the choice between the two is one of function in a key; and \"other\".

**Both offered** is the percentage of the class's frames where both analysts' readings of that layer are offered. The other columns explain the readings of that layer that are not offered. They count readings rather than frames, since a frame can miss both of its analysts' readings:
- **Cannot produce:** the engine has no way to produce the reading. For a key or a chord, only the reasons that concern it alone count: a key outside the engine's keys or never proposed from the notes, a chord outside the chord templates or never proposed from the notes.
- **In the beam, not offered:** a hypothesis in the beam contains the reading, but it is not offered. Beside it are the mean rank and mean shortfall of these readings. The rank is a reading's place among the distinct readings of the layer that the beam contains (distinct keys, chords or whole readings), each ranked by the best score of a hypothesis containing it; 1 is the reading of the best hypothesis. The shortfall is how far the best score of a hypothesis containing it lies below the best hypothesis's.
- **Not in the beam:** no hypothesis in the beam contains the reading. Either the hypotheses that contained it were all pruned (dropped from the beam), or none ever contained it. **Pruned because the beam was full** means the last of them were pruned because the beam was full of better-scoring ones. **Pruned by the limit on chord hypotheses** means the last of them were pruned because the beam already had as many chord hypotheses as it may, each read by a better-scoring hypothesis, and they read another. This column says which limit pruned them, not how much the limit costs: the cost of the limit on chord hypotheses is given under **Details**. **Mean quarter notes until pruned** is how many quarter notes after the frame's slice began the last of them was pruned; 0 means on arrival. **Dropped when proposed** means no hypothesis ever contained the reading, and at the frame's slice the limit on new readings per slice dropped a reading that contains it while keeping none that does. Since a new reading has no bass yet, this check ignores the inversion. **Never in a hypothesis** covers the rest.
";

/// Renders what the table shows, the set's table, and what its classes and columns mean, collapsed.
pub fn render_disagreements(set: &SetDiagnosis) -> String {
    let definitions = details("How the classes and columns are defined", DISAGREEMENT_DEFINITIONS);
    format!("{DISAGREEMENT_SUMMARY}\n{}\n{definitions}", class_table(set))
}

/// Renders the table of a set's disagreement classes, with their total.
pub fn class_table(set: &SetDiagnosis) -> String {
    let mut total = ClassTally::default();
    let mut rows: Vec<Vec<String>> = Vec::new();
    for (name, class) in &set.disagreements {
        rows.push(class_row(name, &class.layer, class));
        total.merge(class);
    }
    rows.push(class_row("all", "each class's", &total));
    table(&DISAGREEMENT_HEADER, &rows)
}

fn class_row(name: &str, layer: &str, class: &ClassTally) -> Vec<String> {
    let below = class.missing_below_cutoff.max(1) as f64;
    vec![
        name.to_string(),
        layer.to_string(),
        class.frames.to_string(),
        share(class.top_matches_either, class.frames),
        share(class.both_offered, class.frames),
        class.missing_unproducible.to_string(),
        class.missing_below_cutoff.to_string(),
        format!("{:.1}", class.below_cutoff_rank as f64 / below),
        format!("{:.1}", class.below_cutoff_gap / below),
        class.missing_cut_by_width.to_string(),
        class.missing_cut_by_chord_hypotheses.to_string(),
        format!("{:.1}", class.mean_pruned_after()),
        class.missing_cut_at_proposal.to_string(),
        class.missing_never_held.to_string(),
    ]
}
