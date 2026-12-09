//! Prints the counts of `probe_figures` as plain tables.

use super::probe_figures::{FigureCounts, Tally};
use std::fmt::Write;

pub fn report(set: &str, counts: &FigureCounts) -> String {
    let mut out = String::new();
    let total = counts.tallies.get(&("all".into(), "all".into())).map_or(0, |t| t.frames);
    let _ = writeln!(out, "## {set}\n");
    let _ = writeln!(
        out,
        "| grouping | group | frames | right gained | right lost | right net | right net, points | right or written differently gained | lost | net | net, points |"
    );
    let _ = writeln!(out, "|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|");
    for ((grouping, group), tally) in &counts.tallies {
        let _ = writeln!(out, "| {grouping} | {group} | {} |", row(tally, total));
    }
    if !counts.offers.is_empty() {
        let _ = writeln!(
            out,
            "\n| experts differ in | frames | first-ranked matches either | re-read matches either | both chords: first-ranked or re-read | both labels: first-ranked or re-read | both chords offered | chords offered per frame | both chords offered or re-read | chords per frame | both chords offered or re-read at the time | chords per frame |"
        );
        let _ = writeln!(out, "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|");
        for (class, offers) in &counts.offers {
            let share = |n: u64| format!("{:.1}%", 100.0 * n as f64 / offers.frames.max(1) as f64);
            let mean = |n: u64| format!("{:.2}", n as f64 / offers.frames.max(1) as f64);
            let _ = writeln!(
                out,
                "| {class} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |",
                offers.frames,
                share(offers.final_matches_either),
                share(offers.read_matches_either),
                share(offers.both_chords),
                share(offers.both_full),
                share(offers.both_offered),
                mean(offers.offered),
                share(offers.both_offered_or_read),
                mean(offers.offered_or_read),
                share(offers.both_offered_or_now),
                mean(offers.offered_or_now)
            );
        }
    }
    out
}

fn row(tally: &Tally, total: u64) -> String {
    let net = |gained: u64, lost: u64| gained as i64 - lost as i64;
    let points = |n: i64| format!("{:+.2}", 100.0 * n as f64 / total.max(1) as f64);
    let (full, eq) = (net(tally.full_gained, tally.full_lost), net(tally.eq_gained, tally.eq_lost));
    format!(
        "{} | {} | {} | {full:+} | {} | {} | {} | {eq:+} | {}",
        tally.frames,
        tally.full_gained,
        tally.full_lost,
        points(full),
        tally.eq_gained,
        tally.eq_lost,
        points(eq)
    )
}
