//! Tables of the round 17 bass probe: frames and spans by class and corpus,
//! first those full eq does not credit, then all of them.

use super::probe_bass::SpanRecord;
use std::collections::BTreeMap;
use std::fmt::Write;

const CORPORA: [&str; 9] = ["all", "abc_dcml", "haydnsun", "bps", "mps", "tavern", "wir", "wirwtc", "other"];
/// How many of the largest uncredited spans to list per corpus.
const EXAMPLES: usize = 6;

/// Frames and spans in one cell.
type Cell = (usize, usize);

pub fn report(records: &[SpanRecord]) -> String {
    let mut out = String::new();
    let errors: Vec<SpanRecord> = records.iter().filter(|r| r.kind != "right").cloned().collect();
    for (title, uncredited) in [("frames full eq does not credit", true), ("all frames", false)] {
        writeln!(out, "## {title} (frames / spans)\n").unwrap();
        for dimension in dimensions(&errors) {
            table(&mut out, &errors, &dimension, uncredited);
        }
    }
    let right: Vec<SpanRecord> = records.iter().filter(|r| r.kind == "right").cloned().collect();
    if !right.is_empty() {
        writeln!(out, "## Frames the reading ranked first gets right, as a control (frames / spans)\n")
            .unwrap();
        table(&mut out, &right, "undercut", false);
    }
    examples(&mut out, &errors);
    out
}

fn dimensions(records: &[SpanRecord]) -> Vec<String> {
    let mut names: Vec<String> =
        records.iter().flat_map(|r| r.features.keys().map(|k| k.to_string())).collect();
    names.sort();
    names.dedup();
    names
}

fn table(out: &mut String, records: &[SpanRecord], dimension: &str, uncredited: bool) {
    let mut cells: BTreeMap<String, BTreeMap<&str, Cell>> = BTreeMap::new();
    for record in records {
        let frames = if uncredited { record.uncredited } else { record.frames };
        let Some(class) = record.features.get(dimension).filter(|_| frames > 0) else { continue };
        let row = cells.entry(class.clone()).or_default();
        for corpus in ["all", record.corpus.as_str()] {
            let cell = row.entry(CORPORA.iter().find(|c| **c == corpus).unwrap_or(&"other")).or_default();
            *cell = (cell.0 + frames, cell.1 + 1);
        }
    }
    writeln!(out, "| {dimension} | {} |", CORPORA.join(" | ")).unwrap();
    writeln!(out, "|---{}|", "|---:".repeat(CORPORA.len())).unwrap();
    let mut rows: Vec<_> = cells.into_iter().collect();
    rows.sort_by_key(|(_, row)| std::cmp::Reverse(row.get("all").map_or(0, |c| c.0)));
    for (class, row) in rows {
        let cell = |c: &&str| row.get(c).map_or("-".into(), |(f, s)| format!("{f} / {s}"));
        writeln!(out, "| {class} | {} |", CORPORA.iter().map(cell).collect::<Vec<_>>().join(" | ")).unwrap();
    }
    writeln!(out).unwrap();
}

fn examples(out: &mut String, records: &[SpanRecord]) {
    writeln!(out, "## Largest uncredited spans\n").unwrap();
    for corpus in &CORPORA[1..] {
        let mut picked: Vec<&SpanRecord> = records.iter().filter(|r| r.corpus == *corpus).collect();
        picked.sort_by_key(|r| std::cmp::Reverse(r.uncredited));
        for r in picked.iter().take(EXAMPLES).filter(|r| r.uncredited > 0) {
            let classes: Vec<&str> = r.features.values().map(String::as_str).collect();
            let line =
                format!("{} m{}: {} vs {}, {} frames", r.piece, r.measure, r.expert, r.engine, r.uncredited);
            writeln!(out, "- {line}; {}", classes.join("; ")).unwrap();
        }
    }
}
