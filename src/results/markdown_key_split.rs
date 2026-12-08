//! Renders the split of key errors on `tune`: each kind of key difference, the part of it that is
//! labelling practice and the part that is error, by kind and by corpus.

use super::markdown_errors::ordered;
use super::markdown_table::table;
use super::set_names::row_name;
use crate::diagnose::key_split::KEY_SPLIT_KINDS;
use crate::diagnose::key_split_tally::PIVOT_REACH;
use crate::diagnose::summary::SetDiagnosis;

const INTRODUCTION: &str = "The frames that **Where the errors are** counts as key errors on `tune` are mostly not errors of hearing: in much of the music where the final reading has another key than the expert, it names the expert's chord, and the two differ only in how they write it. This split, for reports only, sorts every frame of the key group into one kind of key difference, taking the first that fits:
- **Pivot placement:** the same chord (root, quality and inversion), and the expert has the engine's key within {REACH} quarter notes, so that one side changes key a little earlier or later.
- **Applied chord against a key:** the same chord, written by one side as an applied chord (V/V in C) where the other reads it in the key it tonicizes (V in G).
- **Parallel mode:** the same tonic in the other mode.
- **Key with no tonic chord:** the final reading's key area (a run of its labels in one key) never labels a chord as that key's tonic in root position or first inversion.
- **Other,** with the same chord or a different one.

A frame is **practice** (a difference in how the music is written rather than in how it is heard) when its key is the expert's written differently, as in [The key on its own](#the-key-on-its-own), or when the two name the identical chord, and **error** when neither holds. The reach of {REACH} quarter notes only moves frames between kinds that are all practice, since a pivot needs the identical chord.
";

const COLLECTIONS_INTRODUCTION: &str = "By corpus, as a percentage of each set's frames: all key errors, their practice and error parts, and the error part of each kind that has any.
";

pub fn render_key_split(sets: &[SetDiagnosis]) -> String {
    let Some(tune) = sets.iter().find(|s| s.name == "tune") else {
        return String::new();
    };
    let introduction = INTRODUCTION.replace("{REACH}", &format!("{PIVOT_REACH}"));
    format!(
        "{introduction}\n{}\n{}\n{COLLECTIONS_INTRODUCTION}\n{}",
        kinds_table(tune),
        footing_note(tune),
        collections_table(&ordered(sets))
    )
}

fn kinds_table(set: &SetDiagnosis) -> String {
    let header =
        ["kind", "frames", "% of tune", "practice: key written differently", "practice: same chord", "error"];
    let row = |name: &str, c: &crate::diagnose::key_split_tally::SplitCounts| {
        let cells = [c.key_credited, c.same_chord, c.error].map(|part| hundredths(part, set.frames));
        let mut row = vec![name.to_string(), c.frames.to_string(), hundredths(c.frames, set.frames)];
        row.extend(cells);
        row
    };
    let mut rows: Vec<Vec<String>> =
        KEY_SPLIT_KINDS.iter().map(|k| row(k.label(), &set.key_split.kind(k.name()))).collect();
    rows.push(row("all", &set.key_split.total()));
    table(&header, &rows)
}

fn footing_note(set: &SetDiagnosis) -> String {
    let f = &set.key_split.footing;
    format!(
        "The final reading has {} key areas without a tonic chord on `tune`, holding {}% of its frames; the key is right in {}% of them, against {}% in the {} areas with one.\n",
        f.areas_without_tonic,
        hundredths(f.frames_without_tonic, set.frames),
        tenths(f.right_without_tonic, f.frames_without_tonic),
        tenths(f.right_with_tonic, f.frames_with_tonic),
        f.areas_with_tonic
    )
}

fn collections_table(sets: &[&SetDiagnosis]) -> String {
    let erring: Vec<_> = KEY_SPLIT_KINDS
        .iter()
        .filter(|k| sets.iter().any(|s| s.key_split.kind(k.name()).error > 0))
        .collect();
    let mut header: Vec<String> = ["set", "key errors", "practice", "error"].map(String::from).to_vec();
    header.extend(erring.iter().map(|k| format!("error: {}", k.label())));
    let header: Vec<&str> = header.iter().map(String::as_str).collect();
    let row = |set: &&SetDiagnosis| {
        let total = set.key_split.total();
        let mut cells = vec![row_name(&set.name), tenths(total.frames, set.frames)];
        cells.push(tenths(total.frames - total.error, set.frames));
        cells.push(tenths(total.error, set.frames));
        cells.extend(erring.iter().map(|k| hundredths(set.key_split.kind(k.name()).error, set.frames)));
        cells
    };
    table(&header, &sets.iter().map(row).collect::<Vec<_>>())
}

fn tenths(part: u64, whole: u64) -> String {
    format!("{:.1}", rate(part, whole))
}

fn hundredths(part: u64, whole: u64) -> String {
    format!("{:.2}", rate(part, whole))
}

fn rate(part: u64, whole: u64) -> f64 {
    if whole == 0 { 0.0 } else { 100.0 * part as f64 / whole as f64 }
}
