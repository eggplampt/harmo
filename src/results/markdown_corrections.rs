//! Renders the note on the test pieces whose labels are corrected,
//! with the figures on the labels as published when they were measured.

use super::markdown_accuracy::feature_table;
use super::markdown_blocks::details;
use crate::bench::report::SetRecord;

/// The sets given rows on the uncorrected labels: those with corrected pieces, then all of test.
const SETS: [&str; 8] = [
    "anet-test-wir",
    "anet-test-abc_dcml",
    "anet-test-mps",
    "anet-test-wirwtc",
    "anet-test-haydnsun",
    "anet-test-tavern",
    "anet-test-bps",
    "anet-test",
];

const SUMMARY: &str = "**Corrected labels.** The engine is scored on labels that are corrected in 21 test pieces where they contradict the score, while AugmentedNet's figures were scored on the labels as published. In 17 of these pieces the corrections change labels that AugmentedNet was scored against.
";

const NOTE: &str = "Each correction was checked against the notes of every part in the score; inversions that follow a common practice, such as naming the chord above a pedal, are left as published.

- **WiR.** The measure numbers of Schumann's Dichterliebe no. 10 are moved back a bar to match the score. In no. 16, mm. 32-34 are labeled in G-sharp major instead of repeating the E-major labels of mm. 16-18, and the chords of mm. 41 and 55 are put in first inversion (i6, II6), where the left hand plays their thirds. In Bach's chorale 010, the second analysis's i at m. 6 becomes i6, as in the main analysis.
- **ABC.** In Beethoven's Op. 59 no. 2/iii, the labels from m. 50 on are moved five bars later, and a viio2 over a trill without C natural becomes viiø2. In Op. 74/iii, the key from m. 114 is G minor instead of C minor, and three inversions are corrected (mm. 100, 240, 241). In Op. 135/ii, a second ending that the published labels fold into the first is restored, so that the later labels no longer fall a bar early, and the ii7 of m. 69 (score m. 70) becomes vi7, the chord that sounds. Inversions are corrected in Op. 18 no. 1/iii (m. 66), Op. 59 no. 1/i (mm. 115, 147, 247) and Op. 95/iii (mm. 46, 106, 162).
- **MPS.** In Mozart's K. 457/iii, the second analysis's i becomes i6 at mm. 229, 291 and 293, where the bass holds E-flat and G.
- **WiR WTC.** In Bach's Prelude in F minor (WTC I/12), the figure iv6b5 at m. 4, which names D-double-flat, becomes iv65.
- **Haydn Sun.** In Haydn's Op. 20, German sixths written Ger7 become Ger43 (no. 3/iv, m. 8) and Ger65 (no. 3/iv, m. 81; no. 6/iv, m. 25), after the cello's bass. Other inversions are corrected in no. 3/iv (mm. 16, 35, 85), no. 6/iv (mm. 36, 61), no. 2/ii (mm. 7, 28) and no. 5/iii (m. 79), and the vi of no. 5/iii, m. 6, whose root never sounds, becomes I.
- **TAVERN.** In Beethoven's WoO 75, both analyses keep the F minor of m. 461 through the coda, which returns to F major at m. 487; they now name F major there. Their dominant sevenths at mm. 23, 72 and 121, which never have C in the bass, become V42 and then V65 or V43, and four applied chords are given the inversion that sounds (mm. 105, 213-215). In WoO 78, both analyses place the labels of m. 102 a beat and a half early; they are moved, and the six-four the bar opens with is labeled. Single inversions are corrected in WoO 78 (m. 93), WoO 77 (m. 35, and m. 49 in the second analysis) and the second analysis of WoO 70 (mm. 136, 141).
- **BPS.** In Beethoven's Op. 10 no. 3/i, ii6 and iii6 become root position at mm. 289 and 296. In Op. 28/i, three inversions of ii are corrected (mm. 30, 122, 396), and the V7 of m. 177 (B-D-F over a G pedal, leading to C minor) becomes V7/IV.

The corrections in 17 pieces change labels that AugmentedNet was scored against. The other four do not: in Dichterliebe no. 10 the measure numbers are fitted to the score the engine reads, and in K. 457/iii, chorale 010 and WoO 70 only the second analysis is corrected, which counts toward expert agreement but not toward accuracy. No span of a test piece is excluded. `KEY_CORRECTIONS`, `MEASURE_SHIFTS` and `INVERSION_CORRECTIONS` in `tools/prepare_corpus.py` give the reason for each correction.
";

const UNCORRECTED_INTRODUCTION: &str = "The engine's figures on the labels as published, with all of these corrections undone, are below. They come from `harmo results --uncorrected-data DIR`, with a data directory prepared by `uv run tools/prepare_corpus.py --data DIR --no-corrections`.
";

/// Renders the note, with the corrections and any figures on the uncorrected labels collapsed below it.
pub fn render_corrections(uncorrected: Option<&[SetRecord]>) -> String {
    let body = match uncorrected {
        None => NOTE.to_string(),
        Some(sets) => {
            let rows: Vec<&SetRecord> =
                SETS.iter().filter_map(|name| sets.iter().find(|s| s.name == *name)).collect();
            format!("{NOTE}\n{UNCORRECTED_INTRODUCTION}\n{}", feature_table(&rows))
        }
    };
    format!("{SUMMARY}\n{}", details("The corrections", &body))
}
