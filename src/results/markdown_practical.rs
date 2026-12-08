//! Renders the practical verdicts: how much of the music the analysis has right, right but written
//! differently, as a defensible alternative, and unexplained.

use super::judged::JudgedEstimate;
use super::markdown_blocks::{details, named, subsection};
use super::markdown_table::{share, table};
use super::set_names::{family, row_name};
use crate::bench::practical::{CATEGORIES, KINDS, Kind};
use crate::bench::practical_counts::{DELAYS, KindCounts, PracticalCounts, by_category};
use crate::bench::report::SetRecord;
use crate::bench::report_practical::{STANDARD_DELAY, mean_offered};

const HEADLINE_SETS: [&str; 4] = ["anet-test", "tune", "agreement", "agreement-tune"];

const INTRODUCTION: &str = "## How the labels compare with the experts'

This section gives, for each set, the share of labelled frames in each of the four categories defined in [How to read this](#how-to-read-this): right, written differently, defensible and unexplained. The four shares in a row add up to 100. Each set has three rows:
- **Final reading.** The figures in brackets are 95% intervals, found by resampling the set's pieces.
- **Reading at the time.** This is the reading two quarter notes after each moment. It is the fair comparison for a listener, who cannot use music that has not yet sounded.
- **Best of the readings offered.** At each frame, this row takes the best category among all the readings the engine offers there. The more readings the engine offers, the easier this row becomes, so the row also gives the mean number offered. The next table shows how good the extra readings are.

[docs/design/practical-measures.md](docs/design/practical-measures.md) gives each rule with its source, and reports how often judges agreed with the categories on a sample.
";

const KINDS_INTRODUCTION: &str = "Each row gives the share of the set's labelled frames that the rule placed in its category. **Offered** is the share of that row's frames on `tune` at which an expert's label, or the same label written differently, is among the readings the engine offers. A label whose key and chord both differ from the expert's is never counted as defensible.
";

const OFFERED_INTRODUCTION: &str = "Offering many readings would raise the last row of the table above even if most of them were poor. This table therefore judges the **alternative readings**: every reading the engine offers after its first. Each alternative is counted at every frame where it is offered. The table gives how many readings and alternatives are offered per frame, and the share of alternatives in each category. A large unexplained share would mean that the engine pads its list with poor readings.
";

const COLLECTIONS_INTRODUCTION: &str = "These tables repeat the three rows for each collection. The number of pieces in the collection is given beside its name.
";

const KEY_INTRODUCTION: &str = "The key accounts for more differences from the main expert than any other part of the label (see [Where the errors are](#where-the-errors-are)). This table therefore sorts the key of the final reading on its own, whatever the chord:
- **Right:** it is an expert's key.
- **Written differently:** it differs from the expert's key only in one of the ways listed as equivalences. An example is an applied chord such as V/V in C, written by the other side as V in G.
- **Defensible:** it differs in a way that the textbooks leave open. These are a change of key placed at a different chord, a brief turn to a key read as a change of key or the reverse, the other mode of the same tonic, the relative key, and the same key spelled another way.
- **Unexplained:** any other difference.
";

pub fn render_practical(sets: &[SetRecord], judged: Option<&JudgedEstimate>) -> String {
    if !sets.iter().any(|s| s.practical.is_some()) {
        return String::new();
    }
    let headline = named(sets, &HEADLINE_SETS, |s| &s.name);
    let collections = format!(
        "{COLLECTIONS_INTRODUCTION}\n**The test pieces**\n\n{}\n**`tune`**\n\n{}",
        readings_table("collection", &family(sets, "anet-test", |s| &s.name), true),
        readings_table("collection", &family(sets, "tune", |s| &s.name), true),
    );
    [
        INTRODUCTION.to_string(),
        readings_table("set", &headline, false),
        judged.map(|estimate| format!("{}\n", estimate.sentence())).unwrap_or_default(),
        subsection(
            "How good the alternative readings are",
            &format!("{OFFERED_INTRODUCTION}\n{}", alternatives_table(&headline)),
        ),
        details(
            "Which rule placed each frame in its category",
            &format!("{KINDS_INTRODUCTION}\n{}", kinds_table(sets)),
        ),
        subsection("The same figures for each collection", &collections),
        subsection("The key on its own", &format!("{KEY_INTRODUCTION}\n{}", key_table(&headline))),
    ]
    .join("\n")
}

const CATEGORY_HEADER: [&str; 4] = ["right", "written differently", "defensible", "unexplained"];

/// Renders the three readings of each set, the final reading with its intervals. With `pieces`, the first row
/// of each set also gives its number of pieces, and the set is named only on that row.
fn readings_table(first: &str, sets: &[&SetRecord], pieces: bool) -> String {
    let header: Vec<&str> = [first, "reading"].into_iter().chain(CATEGORY_HEADER).collect();
    let mut rows = Vec::new();
    for set in sets {
        let Some(counts) = &set.practical else {
            continue;
        };
        let name = match (pieces, set.pieces) {
            (false, _) => display_name(&set.name),
            (true, 1) => format!("{} (1 piece)", display_name(&set.name)),
            (true, count) => format!("{} ({count} pieces)", display_name(&set.name)),
        };
        let shown = |row: usize| if row == 0 || !pieces { name.clone() } else { String::new() };
        let final_shares = shares_with_intervals(counts, set.practical_intervals.as_deref());
        let at_time = category_shares(&counts.at_time[STANDARD_DELAY], counts.frames);
        let offered = category_shares(&counts.offered_best, counts.frames);
        let readings = [
            ("final reading".to_string(), final_shares),
            ("reading at the time".to_string(), at_time),
            (format!("best of the {:.2} readings offered", mean_offered(counts)), offered),
        ];
        for (row, (reading, shares)) in readings.into_iter().enumerate() {
            rows.push([shown(row), reading].into_iter().chain(shares).collect::<Vec<_>>());
        }
    }
    table(&header, &rows)
}

/// Renders the categories of the final reading's key alone.
fn key_table(sets: &[&SetRecord]) -> String {
    let header: Vec<&str> = ["set"].into_iter().chain(CATEGORY_HEADER).collect();
    let row = |set: &&SetRecord| {
        let counts = set.practical.as_ref().filter(|c| c.key.iter().sum::<u64>() > 0)?;
        let mut cells = vec![display_name(&set.name)];
        cells.extend(counts.key.iter().map(|&count| share(count, counts.frames)));
        Some(cells)
    };
    table(&header, &sets.iter().filter_map(row).collect::<Vec<_>>())
}

fn alternatives_table(sets: &[&SetRecord]) -> String {
    let header: Vec<&str> = ["set", "readings offered per frame", "alternatives per frame"]
        .into_iter()
        .chain(CATEGORY_HEADER)
        .collect();
    let row = |set: &&SetRecord| {
        let counts = set.practical.as_ref()?;
        let alternatives: u64 = counts.alternatives.iter().sum();
        let per_frame = |count: u64| format!("{:.2}", count as f64 / counts.frames.max(1) as f64);
        let mut cells =
            vec![display_name(&set.name), per_frame(counts.offered_readings), per_frame(alternatives)];
        cells.extend(category_shares(&counts.alternatives, alternatives));
        Some(cells)
    };
    table(&header, &sets.iter().filter_map(row).collect::<Vec<_>>())
}

fn display_name(set: &str) -> String {
    match set {
        "anet-test" => "test".to_string(),
        "tune" => "tune".to_string(),
        other => row_name(other),
    }
}

fn shares_with_intervals(counts: &PracticalCounts, intervals: Option<&[(f64, f64)]>) -> Vec<String> {
    let cell = |(index, &frames): (usize, &u64)| match intervals.and_then(|i| i.get(index)) {
        Some((low, high)) => format!("{} [{low:.1}, {high:.1}]", share(frames, counts.frames)),
        None => share(frames, counts.frames),
    };
    by_category(&counts.any).iter().enumerate().map(cell).collect()
}

fn category_shares(kinds: &KindCounts, frames: u64) -> Vec<String> {
    by_category(kinds).iter().map(|&count| share(count, frames)).collect()
}

fn kinds_table(sets: &[SetRecord]) -> String {
    let counts = |name: &str| sets.iter().find(|s| s.name == name).and_then(|s| s.practical.as_ref());
    let (Some(test), Some(tune)) = (counts("anet-test"), counts("tune")) else {
        return String::new();
    };
    let row = |kind: &Kind| {
        let index = kind.index();
        vec![
            kind.category().name().to_string(),
            kind.name().to_string(),
            share(test.any[index], test.frames),
            share(tune.any[index], tune.frames),
            share(tune.offered[index], tune.any[index]),
        ]
    };
    let is_found = |kind: &&Kind| test.any[kind.index()] + tune.any[kind.index()] > 0;
    let rows: Vec<_> = KINDS.iter().filter(is_found).map(row).collect();
    table(&["category", "decided by", "test", "tune", "offered"], &rows)
}

/// Renders the categories of the reading at the time at each delay, then of the final reading.
pub fn delays_table(sets: &[&SetRecord]) -> String {
    let header: Vec<&str> = ["set", "reading"].into_iter().chain(CATEGORY_HEADER).collect();
    let mut rows = Vec::new();
    for set in sets {
        let Some(counts) = &set.practical else {
            continue;
        };
        let row = |reading: String, kinds: &KindCounts| {
            let mut cells = vec![display_name(&set.name), reading];
            cells.extend(category_shares(kinds, counts.frames));
            cells
        };
        let delayed = DELAYS.iter().zip(&counts.at_time);
        rows.extend(delayed.map(|(delay, kinds)| row(later(*delay), kinds)));
        rows.push(row("final reading".to_string(), &counts.any));
    }
    table(&header, &rows)
}

/// Renders the categories of the second expert's labels and of the final reading, each against the main expert.
pub fn peer_table(sets: &[&SetRecord]) -> String {
    let header: Vec<&str> =
        ["set", "judged against the main expert"].into_iter().chain(CATEGORY_HEADER).collect();
    let mut rows = Vec::new();
    for set in sets {
        let Some(counts) = set.practical.as_ref().filter(|c| c.peer_frames > 0) else {
            continue;
        };
        let row = |who: &str, kinds: &KindCounts, frames: u64| {
            let mut cells = vec![display_name(&set.name), who.to_string()];
            cells.extend(category_shares(kinds, frames));
            cells
        };
        rows.push(row("the second expert", &counts.peer, counts.peer_frames));
        rows.push(row("the final reading", &counts.main, counts.frames));
    }
    table(&header, &rows)
}

const _: () = assert!(CATEGORY_HEADER.len() == CATEGORIES.len());

/// Names the reading taken the given number of quarter notes after a moment.
fn later(delay: f64) -> String {
    if delay == 0.0 {
        "as it sounds".to_string()
    } else if delay == 1.0 {
        "1 quarter note later".to_string()
    } else {
        format!("{delay} quarter notes later")
    }
}
