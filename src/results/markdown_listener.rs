//! Renders the measures of the engine as a listener: how soon it offers readings,
//! how often its readings change, how often the key it holds is open between rival keys, how well its scores predict the analyst's reading,
//! how far back the search could still change its mind, and which spans it marks as open.

use super::markdown_blocks::{named, subsection};
use super::markdown_calibration::{render_calibration, render_spans};
use super::markdown_key_status::render_key_status;
use super::markdown_offer_delays::render_offer_delays;
use super::markdown_table::table;
use super::set_names::{family, row_name};
use crate::bench::quantiles::Quantiles;
use crate::bench::report::SetRecord;
use crate::bench::stability::Stability;

/// The sets given rows in this section; their corpora are given under Details.
const TOP_SETS: [&str; 4] = ["anet-test", "tune", "agreement", "agreement-tune"];

const INTRODUCTION: &str = "## The listener

The engine reads a piece from left to right, as a listener hears it. After each slice it keeps a beam of hypotheses: what a listener might believe at that point. Offered readings, and the readings held at the moment behind **key now** and **full now**, are read from the beam two quarter notes after each moment. The top reading is traced back from the best hypothesis at the end of the piece, so it can differ from what the engine believed at the time.
";

const STABILITY_INTRODUCTION: &str = "Changes per bar of the key and of the chord (root, quality and inversion, whatever the key) in three sequences of readings: the main analyst's; the readings held at the moment (the key of the best hypothesis and the chord of the best chord hypothesis); and the top reading. Only frames that the main analyst labels count, and a change is counted between two consecutive such frames that both have a reading and differ. A bar is a measure of the score. **Key: settled** counts the changes of the key held at the moment only between the frames where that key is settled, as defined in the next subsection, and passes over the frames where it is open: a key held that moves from C through frames open between C and G to a settled G changes once, and one that returns to a settled C does not change.
";

const NOW_KEY_INTRODUCTION: &str = "The changes of the key held at the moment, per bar, by how they arise. In a change **within one hypothesis**, the best hypothesis behind the later moment reads the moment before in the old key, so it changes key there itself. In a **change of best hypothesis**, it already reads the moment before in the new key: a different hypothesis has taken the lead, and the key held changes because the engine has revised what it heard. A change is **undone** when the key held returns to the key it left within four quarter notes, with no frame between them left without a key; the change away, any changes before the return and the return itself all count.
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
        render_key_status(&top),
        render_calibration(sets, margins),
        subsection("How far back the search can still revise", &window_body(&top)),
        render_spans(&top),
    ];
    sections.join("\n")
}

fn stability_body(sets: &[&SetRecord]) -> String {
    format!(
        "{STABILITY_INTRODUCTION}\n{}\n{NOW_KEY_INTRODUCTION}\n{}",
        stability_table(sets),
        now_key_table(sets)
    )
}

fn now_key_table(sets: &[&SetRecord]) -> String {
    let header = ["set", "key: now", "within one hypothesis", "change of best hypothesis", "undone"];
    let row = |set: &&SetRecord| {
        let cells = set.stability.as_ref().map_or(vec![], now_key_cells);
        std::iter::once(row_name(&set.name)).chain(cells).collect()
    };
    table(&header, &sets.iter().map(row).collect::<Vec<_>>())
}

fn now_key_cells(stability: &Stability) -> Vec<String> {
    let rate = |changes: u64| format!("{:.2}", changes as f64 / stability.bars.max(1) as f64);
    let (all, kinds) = (stability.now.key, stability.now_key);
    let swaps = all.saturating_sub(kinds.within_hypothesis);
    [all, kinds.within_hypothesis, swaps, kinds.undone].map(rate).to_vec()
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
    let header = [
        "set",
        "bars",
        "key: analyst",
        "key: now",
        "key: top",
        "key: settled",
        "chord: analyst",
        "chord: now",
        "chord: top",
    ];
    let row = |set: &&SetRecord| {
        let cells = set.stability.as_ref().map_or(vec![], stability_cells);
        std::iter::once(row_name(&set.name)).chain(cells).collect()
    };
    table(&header, &sets.iter().map(row).collect::<Vec<_>>())
}

fn stability_cells(stability: &Stability) -> Vec<String> {
    let rate = |changes: u64| format!("{:.2}", changes as f64 / stability.bars.max(1) as f64);
    let (expert, now, top) = (stability.expert, stability.now, stability.top);
    let rates = [expert.key, now.key, top.key, stability.settled_key, expert.chord, now.chord, top.chord];
    let rates = rates.map(rate);
    std::iter::once(stability.bars.to_string()).chain(rates).collect()
}
