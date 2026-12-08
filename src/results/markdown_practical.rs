//! Renders the practical verdicts: how much of the music the analysis has right, right but written
//! differently, as a defensible alternative, and unexplained.

use super::judged::JudgedEstimate;
use super::markdown_blocks::{details, named};
use super::markdown_table::{share, table};
use super::set_names::{family, row_name};
use crate::bench::practical::{CATEGORIES, KINDS, Kind};
use crate::bench::practical_counts::{DELAYS, KindCounts, PracticalCounts, by_category};
use crate::bench::report::SetRecord;
use crate::bench::report_practical::{STANDARD_DELAY, mean_offered};

const HEADLINE_SETS: [&str; 4] = ["anet-test", "tune", "agreement", "agreement-tune"];

const INTRODUCTION: &str = "## How right the analysis is in practice

[docs/design/practical-measures.md](docs/design/practical-measures.md) sets these figures out and reports how often judges agree with them. Each frame that an expert labels falls into one of four categories, decided by the experts' labels, the notes of the score and cited rules of labelling, never by the engine's own scores:
- **Right:** the label is exactly the one an expert of the piece gives.
- **Written differently:** the label names what an expert's label names, written another way: full eq credits it, or it names the expert's chord in the expert's key under another numeral.
- **Defensible:** the label differs from every expert's in a way that the sources leave open: a change of key placed at another chord, a tonicization against a modulation, the other mode of the same tonic, the relative key or the same key spelled another way, the lowest sounding note taken as the bass, a seventh that sounds in part of the chord, V against vii, or another chord that fits the sounding notes at least as well as the expert's, both over the chord and at the moment itself. A label whose key and chord both differ is not defensible.
- **Unexplained:** everything else: a difference that none of these rules accounts for. It is a ceiling on what is wrong and not a count of errors.

Each set has three rows:
- **The final reading:** the engine's one answer once it has heard the whole piece. Its 95% intervals in brackets come from resampling the set's pieces.
- **The reading at the time:** what the engine holds about a moment two quarter notes after it sounds. This is the fair comparison for a listener, who cannot use what has not yet sounded.
- **The best of the readings offered:** the engine offers up to four whole readings at each moment, as they stand two quarter notes after it, and here each frame takes the best category among them. Offering more readings makes this row easier, so the mean number offered is given beside it, and the next table says how good the offered alternatives are.

The four shares of a row add to 100.
";

const KINDS_INTRODUCTION: &str = "Each category by how it was decided, as a percentage of the set's labelled frames. **Offered** is the share of the kind's frames on `tune` where an expert's reading, or an equivalent of it, is among the readings the engine offers.
";

const DELAY_INTRODUCTION: &str = "The same categories for the **reading at the time**: what the engine holds about a moment once it has heard the given number of quarter notes past it. The other figures at the time use two quarter notes. The last row of each set is the final reading, which has heard the whole piece.
";

const PEER_INTRODUCTION: &str = "On pieces with two analyses, the second expert's labels are put through the same rules as a reading, against the main expert's. The rows beside them judge the final reading against the main expert alone, so that the two are measured alike. The second expert's **unexplained** share is music where two experts differ in a way the rules do not account for, which shows how far that category overstates what is wrong.
";

const OFFERED_INTRODUCTION: &str = "### What the offered readings are worth

A list could do well in the table above by being long. This table looks at the offered **alternatives**, every reading offered after the first, each counted at each frame where it is offered: how many are offered per frame, and what share of them is itself right, written differently, defensible or unexplained. A list padded with poor readings shows as a large unexplained share.
";

pub fn render_practical(sets: &[SetRecord], judged: Option<&JudgedEstimate>) -> String {
    if !sets.iter().any(|s| s.practical.is_some()) {
        return String::new();
    }
    let mut corpora = family(sets, "anet-test", |s| &s.name);
    corpora.extend(family(sets, "tune", |s| &s.name));
    [
        INTRODUCTION.to_string(),
        headline_table(&named(sets, &HEADLINE_SETS, |s| &s.name)),
        judged.map(|estimate| format!("{}\n", estimate.sentence())).unwrap_or_default(),
        details("The final reading by collection", &collections_table(&corpora)),
        OFFERED_INTRODUCTION.to_string(),
        alternatives_table(&named(sets, &HEADLINE_SETS, |s| &s.name)),
        details("By how each category was decided", &format!("{KINDS_INTRODUCTION}\n{}", kinds_table(sets))),
        format!("### The reading at the time, by how much later it is taken\n\n{DELAY_INTRODUCTION}"),
        delays_table(&named(sets, &["anet-test", "tune"], |s| &s.name)),
        format!("### The second expert under the same rules\n\n{PEER_INTRODUCTION}"),
        peer_table(&named(sets, &["agreement", "agreement-tune", "tune-tavern"], |s| &s.name)),
    ]
    .join("\n")
}

const CATEGORY_HEADER: [&str; 4] = ["right", "written differently", "defensible", "unexplained"];

fn headline_table(sets: &[&SetRecord]) -> String {
    let header: Vec<&str> = ["set", "reading"].into_iter().chain(CATEGORY_HEADER).collect();
    let mut rows = Vec::new();
    for set in sets {
        let Some(counts) = &set.practical else {
            continue;
        };
        let row = |reading: String, shares: Vec<String>| {
            [display_name(&set.name), reading].into_iter().chain(shares).collect::<Vec<_>>()
        };
        let final_shares = shares_with_intervals(counts, set.practical_intervals.as_deref());
        rows.push(row("the final reading".to_string(), final_shares));
        let at_time = category_shares(&counts.at_time[STANDARD_DELAY], counts.frames);
        rows.push(row("the reading at the time".to_string(), at_time));
        let offered = format!("the best of the {:.2} readings offered", mean_offered(counts));
        rows.push(row(offered, category_shares(&counts.offered_best, counts.frames)));
    }
    table(&header, &rows)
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

fn collections_table(sets: &[&SetRecord]) -> String {
    let header: Vec<&str> = ["set", "frames"].into_iter().chain(CATEGORY_HEADER).collect();
    let row = |set: &&SetRecord| {
        let counts = set.practical.as_ref()?;
        let mut cells = vec![display_name(&set.name), counts.frames.to_string()];
        cells.extend(shares_with_intervals(counts, set.practical_intervals.as_deref()));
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

fn delays_table(sets: &[&SetRecord]) -> String {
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

fn peer_table(sets: &[&SetRecord]) -> String {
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
