//! Renders the measures of the engine as a listener: how soon it offers readings,
//! how often its readings change, how well its scores predict the analyst's reading,
//! how far back the search could still change its mind, and which spans it marks as open.

use super::markdown_blocks::{named, subsection};
use super::markdown_calibration::{render_calibration, render_spans};
use super::markdown_offer_delays::render_offer_delays;
use super::markdown_table::table;
use super::set_names::{family, row_name};
use crate::bench::quantiles::Quantiles;
use crate::bench::report::SetRecord;
use crate::bench::stability::Stability;

/// The sets given rows in this section; their corpora are given under Details.
const TOP_SETS: [&str; 4] = ["anet-test", "tune", "agreement", "agreement-tune"];

const INTRODUCTION: &str = "## The listener

The engine reads a piece from left to right, as a listener hears it. After each slice it keeps a beam of hypotheses: what a listener might believe at that point. Offered readings, and the readings held at the moment behind **key now** and **RN now**, are read from the beam two quarter notes after each moment. The top reading is traced back from the best hypothesis at the end of the piece, so it can differ from what the engine believed at the time.
";

const STABILITY_INTRODUCTION: &str = "Changes per bar of the key and of the chord (root, quality and inversion, whatever the key) in three sequences of readings: the main analyst's; the readings held at the moment (the key of the best hypothesis and the chord of the best chord hypothesis); and the top reading. Only frames that the main analyst labels count, and a change is counted between two consecutive such frames that both have a reading and differ. A bar is a measure of the score.
";

const WINDOW_INTRODUCTION: &str = "Each hypothesis extends one hypothesis of the slice before. Following every hypothesis left at the end of the piece back slice by slice until they meet in one hypothesis gives their latest common ancestor. Every slice after it is still held by two or more of those hypotheses, which may read it differently: for that stretch the engine has not settled on one account of what it heard. The **revision window** is the time from the start of the first such slice to the end of the piece, in quarter notes. It is 0 when one hypothesis is left at the end, and the length of the piece when the hypotheses have no common ancestor. The quantiles are taken over the pieces of each set.
";

/// Renders the section; `margins` are the offer margins of the joint list, the keys and the chords.
pub fn render_listener(sets: &[SetRecord], margins: [f64; 3]) -> String {
    let top = named(sets, &TOP_SETS, |s| &s.name);
    let sections = [
        INTRODUCTION.to_string(),
        render_offer_delays(&top),
        subsection("How often the key and the chord change", &stability_body(&top)),
        render_calibration(sets, margins),
        subsection("How far back the search can still revise", &window_body(&top)),
        render_spans(&top),
    ];
    sections.join("\n")
}

fn stability_body(sets: &[&SetRecord]) -> String {
    format!("{STABILITY_INTRODUCTION}\n{}", stability_table(sets))
}

fn window_body(sets: &[&SetRecord]) -> String {
    format!("{WINDOW_INTRODUCTION}\n{}", window_table(sets))
}

/// Renders the changes per bar of each corpus of `tune`.
pub fn render_stability_by_corpus(sets: &[SetRecord]) -> String {
    let note = "Changes per bar in each corpus of `tune`, as defined under **The listener**.\n";
    format!("{note}\n{}", stability_table(&family(sets, "tune", |s| &s.name)))
}

/// Renders the revision window of each corpus of `tune`.
pub fn render_window_by_corpus(sets: &[SetRecord]) -> String {
    let note = "The revision window in each corpus of `tune`, as defined under **The listener**.\n";
    format!("{note}\n{}", window_table(&family(sets, "tune", |s| &s.name)))
}

fn window_table(sets: &[&SetRecord]) -> String {
    let header = ["set", "pieces", "10%", "25%", "median", "75%", "90%", "max"];
    let row = |set: &&SetRecord| {
        let cells = set.revision_window.as_ref().map_or(vec![], window_cells);
        std::iter::once(row_name(&set.name)).chain(cells).collect()
    };
    table(&header, &sets.iter().map(row).collect::<Vec<_>>())
}

fn window_cells(quantiles: &Quantiles) -> Vec<String> {
    let values = quantiles.values.iter().chain([&quantiles.max]).map(|v| format!("{v:.1}"));
    std::iter::once(quantiles.count.to_string()).chain(values).collect()
}

fn stability_table(sets: &[&SetRecord]) -> String {
    let header =
        ["set", "bars", "key: analyst", "key: now", "key: top", "chord: analyst", "chord: now", "chord: top"];
    let row = |set: &&SetRecord| {
        let cells = set.stability.as_ref().map_or(vec![], stability_cells);
        std::iter::once(row_name(&set.name)).chain(cells).collect()
    };
    table(&header, &sets.iter().map(row).collect::<Vec<_>>())
}

fn stability_cells(stability: &Stability) -> Vec<String> {
    let rate = |changes: u64| format!("{:.2}", changes as f64 / stability.bars.max(1) as f64);
    let (expert, now, top) = (stability.expert, stability.now, stability.top);
    let rates = [expert.key, now.key, top.key, expert.chord, now.chord, top.chord].map(rate);
    std::iter::once(stability.bars.to_string()).chain(rates).collect()
}
