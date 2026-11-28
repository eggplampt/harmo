//! Renders the note on the test pieces whose labels are corrected,
//! with the figures on the labels as published when they were measured.

use super::markdown_accuracy::feature_table;
use crate::bench::report::SetRecord;

/// The sets given rows on the uncorrected labels: those with corrected pieces, then all of test.
const SETS: [&str; 3] = ["anet-test-wir", "anet-test-abc_dcml", "anet-test"];

const NOTE: &str = "**Corrected labels.** The engine is scored on labels that are corrected in five test pieces, while AugmentedNet's figures were scored on the labels as published. In WiR, the measure numbers of Schumann's Dichterliebe no. 10 are moved back a bar to match the score, and in no. 16 mm. 32-34 are labeled in G-sharp major instead of repeating the E-major labels of mm. 16-18. In ABC, the labels of Beethoven's Op. 59 no. 2/iii from m. 50 on are moved five bars later, the key of Op. 74/iii from m. 114 is G minor instead of C minor, and in Op. 135/ii a second ending that the published labels fold into the first is restored, so that the later labels no longer fall a bar early. Of these, the corrections of Op. 74/iii and Dichterliebe no. 16 change labels that AugmentedNet's figures were scored against; the other three fit the labels to the scores the engine reads. No span of a test piece is excluded. `KEY_CORRECTIONS` and `MEASURE_SHIFTS` in `tools/prepare_corpus.py` give the reason for each correction.
";

const UNCORRECTED_INTRODUCTION: &str = "The engine's figures on the labels as published, with all five corrections undone, are below. They come from `harmo results --uncorrected-data DIR`, with a data directory prepared by `uv run tools/prepare_corpus.py --data DIR --no-corrections`.
";

/// Renders the note, followed by the figures on the uncorrected labels if they were measured.
pub fn render_corrections(uncorrected: Option<&[SetRecord]>) -> String {
    let Some(sets) = uncorrected else {
        return NOTE.to_string();
    };
    let rows: Vec<&SetRecord> =
        SETS.iter().filter_map(|name| sets.iter().find(|s| s.name == *name)).collect();
    format!("{NOTE}\n{UNCORRECTED_INTRODUCTION}\n{}", feature_table(&rows))
}
