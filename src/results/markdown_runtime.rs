//! Renders the search time of each set, divided by layer.

use super::markdown_table::{percent, table};
use super::set_names::row_name;
use super::set_runtime::SetRuntime;

const HEADER: [&str; 6] = ["set", "pieces", "search", "chord layer", "key layer", "shared"];

const INTRODUCTION: &str = "## Search time by layer

The CPU seconds that the search took, summed over a set's pieces, with each part's share of the search in brackets. The pieces are analyzed in parallel, so the sum is larger than the wall time given in the header. Offering readings and scoring them against the experts are not included. The search's work at each slice is divided into three parts:
- **Chord layer:** proposing chords and scoring them with the chord slice rules; for each chord hypothesis in the beam, scoring the end of its last segment and the change to each proposed chord (the chord close, rival and transition rules); and extending and opening chord hypotheses.
- **Key layer:** proposing readings of the proposed chords in keys, scoring them with the key slice rules, and choosing the candidate readings and their rivals; for each hypothesis in the beam, scoring the end of its last segment and its departure from its key (the key close and departure rules); scoring the change from each hypothesis to each candidate reading with the key transition rules, and choosing the hypotheses that each reading opens after (this step also adds up the chord layer's scores computed before); and extending and opening key hypotheses.
- **Shared:** pruning the beam to its widths, storing the hypotheses kept, and ranking the final hypotheses.
";

pub fn render_runtime(runtimes: &[SetRuntime]) -> String {
    format!("{INTRODUCTION}\n{}", runtime_table(runtimes))
}

/// Formats the search time of each set as a table.
fn runtime_table(runtimes: &[SetRuntime]) -> String {
    table(&HEADER, &runtimes.iter().map(row).collect::<Vec<_>>())
}

fn row(runtime: &SetRuntime) -> Vec<String> {
    let search = &runtime.search;
    let [chord, key, shared] = search.shares();
    let part = |seconds: f64, share: f64| format!("{seconds:.1} ({}%)", percent(share));
    vec![
        row_name(&runtime.name),
        runtime.pieces.to_string(),
        format!("{:.1}", search.total()),
        part(search.chord, chord),
        part(search.key, key),
        part(search.shared, shared),
    ]
}
