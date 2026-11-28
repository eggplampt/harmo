//! Renders what the limit on chord hypotheses costs,
//! from the main evaluation and one with no limit.

use super::markdown_table::{percent, table};
use super::record::ResultsRecord;
use super::set_names::row_name;
use super::set_runtime::SetRuntime;
use crate::bench::report::SetRecord;

/// The sets given rows, in order.
const SETS: [&str; 3] = ["anet-test", "tune", "agreement-tune"];

const HEADER: [&str; 11] = [
    "set",
    "limit",
    "RN",
    "RN eq",
    "key",
    "chord",
    "key offered",
    "chord offered",
    "RN offered",
    "chord hypotheses",
    "search",
];

/// The positions in `FEATURES` of RN, RN eq, key and chord.
const TOP_READING_FEATURES: [usize; 4] = [5, 11, 0, 6];

const INTRODUCTION: &str = "## What the limit on chord hypotheses costs

After each slice the beam keeps at most the number of chord hypotheses given with the search settings, ranked by the best hypothesis that reads each one. A chord hypothesis below that rank is dropped with every hypothesis that reads it, even when the beam has room for them. With `--chord-limit-cost`, `harmo results` evaluates the sets a second time with no such limit (`--chord-hypotheses 0`) and writes this section; the option is off by default because the second evaluation takes about as long as the benchmark. In each pair of rows, the row with no limit shows the readings that the limit costs, and the search column shows the time that it saves. The limit also leaves the beam's room to readings of the chord hypotheses it keeps, often the same chords in other keys, so removing it can lower the key figures.
- **RN, RN eq, key, chord:** the engine's top reading, as in the accuracy tables.
- **Key offered, chord offered:** keys and chords offered one layer at a time, as under **Agreement with two experts**: the share of frames where the two analysts disagree on which both their readings are offered, with the mean number offered per frame in brackets. **RN offered** is the same for whole readings offered from the beam.
- **Chord hypotheses:** the mean number of chord hypotheses kept after each slice.
- **Search:** the search's CPU seconds, summed over the set's pieces.
";

pub fn render_chord_limit(record: &ResultsRecord) -> String {
    let Some(unlimited) = &record.unlimited else {
        return String::new();
    };
    let limit = record.header.settings.get("chord_hypotheses").copied().unwrap_or(0.0).to_string();
    let main = (record.accuracy.as_slice(), record.runtime.as_slice());
    let without = (unlimited.accuracy.as_slice(), unlimited.runtime.as_slice());
    let rows: Vec<Vec<String>> =
        SETS.iter().flat_map(|&set| [row(main, set, &limit), row(without, set, "none")]).flatten().collect();
    format!("{INTRODUCTION}\n{}", table(&HEADER, &rows))
}

/// Returns the row of a set in an evaluation's figures, or nothing if they lack the set.
fn row((accuracy, runtimes): (&[SetRecord], &[SetRuntime]), set: &str, limit: &str) -> Option<Vec<String>> {
    let record = accuracy.iter().find(|s| s.name == set)?;
    let runtime = runtimes.iter().find(|r| r.name == set)?;
    let rate = |i: usize| record.rates.get(i).map_or(String::new(), |r| percent(*r));
    let mut cells = vec![row_name(set), limit.to_string()];
    cells.extend(TOP_READING_FEATURES.map(rate));
    cells.extend(coverage(record));
    cells.extend(search_size(runtime));
    Some(cells)
}

/// Formats the key, chord and RN coverage where the analysts disagree, each with the mean offered.
fn coverage(record: &SetRecord) -> [String; 3] {
    let Some(agreement) = &record.agreement else {
        return Default::default();
    };
    let cell = |rate: f64, offered: f64| format!("{} ({offered:.2})", percent(rate));
    let layer = |i: usize| {
        agreement.layers.as_ref().map_or(String::new(), |l| cell(l.coverage[i], l.mean_offered[i]))
    };
    [layer(0), layer(1), cell(agreement.disagreement_coverage[5], agreement.mean_offered)]
}

fn search_size(runtime: &SetRuntime) -> [String; 2] {
    [format!("{:.1}", runtime.chord_hypotheses_per_slice()), format!("{:.1}", runtime.search.total())]
}
