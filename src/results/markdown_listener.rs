//! Renders the measures of the engine as a listener: how soon it offers readings,
//! how often its readings change, and how often its key at the time is open between rival keys;
//! and, for the Details section, how far back the search could still change its mind and which spans it marks as open.

use super::markdown_blocks::{details, named, subsection};
use super::markdown_calibration::render_spans;
use super::markdown_key_status::render_key_status;
use super::markdown_offer_delays::render_offer_delays;
use super::markdown_practical::delays_table;
use super::markdown_table::table;
use super::set_names::{family, row_name};
use crate::bench::quantiles::Quantiles;
use crate::bench::report::SetRecord;
use crate::bench::stability::Stability;

/// The index of "key now", the key at the time, in `FEATURES`.
const KEY_NOW: usize = 9;

/// The sets given rows in this section; their corpora are given under Details.
const TOP_SETS: [&str; 4] = ["anet-test", "tune", "agreement", "agreement-tune"];

const INTRODUCTION: &str = "## The engine as a listener

The engine is meant to model a listener who hears a piece once, from beginning to end. These figures describe it in that role: how good its reading at the time is, how soon it offers the expert's reading, how often it changes its mind, and how sure it is of the key. How well its scores predict the expert's reading, and how long its reading stays open to revision, are under [Details](#details). [Listener measures](docs/measures.md#listener-measures) in docs/measures.md defines them.
";

const DELAY_INTRODUCTION: &str = "The four categories for the reading at the time, taken once the engine has heard the given number of quarter notes past each moment. The other figures at the time use two quarter notes. The last row of each set is the final reading, which has heard the whole piece.
";

const STABILITY_SUMMARY: &str = "This table gives how often the key and the chord change, per bar, in the main expert's labels, in the engine's readings at the time and in its final reading. The engine's rates are best when close to the expert's. A rate at the time well above the expert's means that the engine changes its mind as it listens.
";

const STABILITY_DEFINITIONS: &str = "The chord is the root, quality and inversion, whatever the key. The readings at the time take the key of the best hypothesis and the chord of the best chord hypothesis. Only frames that the main expert labels count, and a change is counted between two consecutive such frames that both have a reading and differ. A bar is a measure of the score. **Key: at the time, settled only** counts the changes of the key at the time only between the frames where that key is settled, as defined in the next subsection, and passes over the frames where it is open: a key at the time that moves from C through frames open between C and G to a settled G changes once, and one that returns to a settled C does not change.
";

const NOW_KEY_SUMMARY: &str = "This table divides the changes of the key at the time, per bar, by how they arise: whether the engine's best hypothesis moves to a new key itself as the music goes on, or another hypothesis becomes the best, which revises what the engine heard. Changes that are soon undone are counted separately; fewer of them are better.
";

const NOW_KEY_DEFINITIONS: &str = "In a change **within one hypothesis**, the best hypothesis behind the later moment reads the moment before in the old key, so it changes key there itself. In a **change of best hypothesis**, it already reads the moment before in the new key: a different hypothesis has become the best, and the key at the time changes because the engine has revised what it heard. A change is **undone** when the key at the time returns to the key it left within four quarter notes, with no frame between them left without a key; the change away, any changes before the return and the return itself all count.
";

const COMMITTED_SUMMARY: &str = "A listener holds a key once heard and gives it up only when the music has clearly moved. The **committed key** at the time models this: it keeps the key it holds until another key's best hypothesis scores more than the interpretive margin above the committed key's best, or until no hypothesis holds the committed key, and then takes the leading key. It starts as the leading key at the first moment, and like the key at the time it uses only the music up to two quarter notes after each moment. This table gives its changes and undone changes per bar, counted as above, beside those of the key at the time, and how often each is the main expert's key, in percent. The committed key is steadier and less often right, so it shows what a steady listener would name and what that steadiness costs; [committed-key.md](docs/design/committed-key.md) records how it was chosen.
";

const WINDOW_SUMMARY: &str = "This table gives how far before the end of each piece the engine still keeps competing accounts of what it heard, in quarter notes. Over that stretch, the end of the piece decides between them, so it shows how far back music heard later can still revise the engine's reading. The figures are quantiles over the pieces of each set.
";

const WINDOW_DEFINITIONS: &str = "Each hypothesis extends one hypothesis of the slice before. Following every hypothesis left at the end of the piece back slice by slice until they meet in one hypothesis gives their latest common ancestor. Every slice after it is still part of two or more of those hypotheses, which may read it differently: for that stretch the engine has not settled on one account of what it heard. The **revision window** is the time from the start of the first such slice to the end of the piece, in quarter notes. It is 0 when one hypothesis is left at the end, and the length of the piece when the hypotheses have no common ancestor. The quantiles are taken over the pieces of each set.
";

/// Renders the section; `margins` are the offer margins of the joint list, the keys and the chords.
pub fn render_listener(sets: &[SetRecord]) -> String {
    let top = named(sets, &TOP_SETS, |s| &s.name);
    let mut sections = vec![INTRODUCTION.to_string()];
    let delayed = named(sets, &["anet-test", "tune"], |s| &s.name);
    if delayed.iter().any(|s| s.practical.is_some()) {
        let body = format!("{DELAY_INTRODUCTION}\n{}", delays_table(&delayed));
        sections.push(subsection("The reading at the time, by how much later it is taken", &body));
    }
    sections.extend([
        render_offer_delays(&top),
        subsection("How often the key and the chord change", &stability_body(&top)),
        render_key_status(&top),
    ]);
    sections.join("\n")
}

/// Renders how long the reading stays open to revision, for the sets of this section.
pub fn render_window(sets: &[SetRecord]) -> String {
    subsection("How far back the search can still revise", &window_body(&named(sets, &TOP_SETS, |s| &s.name)))
}

/// Renders the spans marked as open, for the sets of this section.
pub fn render_open_spans(sets: &[SetRecord]) -> String {
    render_spans(&named(sets, &TOP_SETS, |s| &s.name))
}

fn stability_body(sets: &[&SetRecord]) -> String {
    let (stability, now_key) = (stability_table(sets), now_key_table(sets));
    let defined = |summary: &str, definitions: &str, table: &str| {
        format!("{summary}\n{}\n{table}", details("How these changes are counted", definitions))
    };
    let first = defined(STABILITY_SUMMARY, STABILITY_DEFINITIONS, &stability);
    let second = defined(NOW_KEY_SUMMARY, NOW_KEY_DEFINITIONS, &now_key);
    format!("{first}\n{second}\n{COMMITTED_SUMMARY}\n{}", committed_table(sets))
}

fn committed_table(sets: &[&SetRecord]) -> String {
    let header = [
        "set",
        "key changes: expert",
        "at the time",
        "committed",
        "undone: at the time",
        "committed",
        "key: at the time",
        "committed",
    ];
    let row = |set: &&SetRecord| {
        let cells = set.stability.as_ref().map_or(vec![], |s| committed_cells(s, set.rates.get(KEY_NOW)));
        std::iter::once(row_name(&set.name)).chain(cells).collect()
    };
    table(&header, &sets.iter().map(row).collect::<Vec<_>>())
}

fn committed_cells(stability: &Stability, key_now: Option<&f64>) -> Vec<String> {
    let rate = |changes: u64| format!("{:.2}", changes as f64 / stability.bars.max(1) as f64);
    let committed = stability.committed_key;
    let changes = [stability.expert.key, stability.now.key, committed.changes];
    let undone = [stability.now_key.undone, committed.undone];
    let right = 100.0 * committed.right as f64 / committed.frames.max(1) as f64;
    let keys = [key_now.map_or(String::new(), |k| format!("{:.1}", 100.0 * k)), format!("{right:.1}")];
    changes.into_iter().chain(undone).map(rate).chain(keys).collect()
}

fn now_key_table(sets: &[&SetRecord]) -> String {
    let header =
        ["set", "key changes at the time", "within one hypothesis", "change of best hypothesis", "undone"];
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
    let definitions = details("How the revision window is measured", WINDOW_DEFINITIONS);
    format!("{WINDOW_SUMMARY}\n{definitions}\n{}", window_table(sets))
}

/// Renders the changes per bar of each corpus of `tune`.
pub fn render_stability_by_corpus(sets: &[SetRecord]) -> String {
    let note = "Changes per bar in each corpus of `tune`, as defined under **The engine as a listener**.\n";
    format!("{note}\n{}", stability_table(&family(sets, "tune", |s| &s.name)))
}

/// Renders the revision window of each corpus of `tune`.
pub fn render_window_by_corpus(sets: &[SetRecord]) -> String {
    let note = "The revision window in each corpus of `tune`, as defined under **How far back the search can still revise** above.\n";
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
        "key: expert",
        "key: at the time",
        "key: final reading",
        "key: at the time, settled only",
        "chord: expert",
        "chord: at the time",
        "chord: final reading",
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bench::committed_key_counts::KeyAtTime;

    #[test]
    fn gives_the_committed_keys_changes_beside_those_at_the_time() {
        let committed_key = KeyAtTime { frames: 4, right: 3, credited: 3, changes: 1, undone: 0 };
        let stability = Stability { bars: 2, committed_key, ..Stability::default() };
        assert_eq!(
            committed_cells(&stability, Some(&0.5)),
            ["0.00", "0.00", "0.50", "0.00", "0.00", "50.0", "75.0"]
        );
    }
}
