//! Renders how often the readings at each score gap below the best are an analyst's,
//! and how many spans `analyze` would mark as open to interpretation at several margins.

use super::markdown_blocks::{details, named, subsection};
use super::markdown_table::{percent, share, table};
use super::set_names::row_name;
use crate::bench::calibration::{CALIBRATION_LISTS, Calibration, GAP_BANDS};
use crate::bench::interpretive_spans::{InterpretiveSpans, MARGINS};
use crate::bench::report::SetRecord;

/// The sets whose calibration is given, in order.
const CALIBRATED_SETS: [&str; 2] = ["tune", "agreement-tune"];

const HEADER: [&str; 8] = [
    "score gap",
    "offered",
    "whole readings: per frame",
    "whole readings: match",
    "keys: per frame",
    "keys: match",
    "chords: per frame",
    "chords: match",
];

const SUMMARY: &str = "Besides its best reading, the engine keeps other readings that score lower. These tables give, for each band of score below the best, how many readings fall in it at a frame and how often they turn out to be an expert's reading. The share that match should fall as the gap grows; it shows how far below the best a reading is still worth offering, and the offer margins were chosen from it.
";

const DEFINITIONS: &str = "For every frame that the main expert labels, these tables take the distinct readings of its slice in the beam two quarter notes later, out to a score gap of 8 below the best, with no limit on their number. A whole reading's **gap** is the best score of the beam minus the best score of a hypothesis containing it; a key's or a chord's is its shortfall, as in the figures offered by layer. Each row is a band of gap: 0 alone, then each band from just above the previous one up to and including its own upper end. **Per frame** is the mean number of readings in the band at a frame, and **match** the share of them that are an expert's reading (the whole Roman numeral, the key, or the chord's root, quality and inversion): on a piece with two analyses, either expert's. **Offered** marks the bands within the current offer margin; the joint list also offers at most four whole readings, so it may leave out readings of those bands, which the by-layer lists offer up to four of each.
";

const SPANS_INTRODUCTION: &str = "`harmo analyze` marks a span of the final reading with `?` when the joint list of readings for its first slice, taken within the interpretive margin rather than the offer margin, includes one other than its own. This table gives the share of the final reading's spans that would be marked at several interpretive margins, with the offer count unchanged, to show how the share grows with the margin. The current interpretive margin is given under **About this run**.
";

/// Renders one table for each calibrated set; `margins` are the offer margins of the joint list,
/// the keys and the chords.
pub fn render_calibration(sets: &[SetRecord], margins: [f64; 3]) -> String {
    let calibrated = named(sets, &CALIBRATED_SETS, |s| &s.name);
    let tables = calibrated.iter().map(|s| format!("**{}**\n\n{}", title(s), set_table(s, margins)));
    let definitions = details("How the bands are measured", DEFINITIONS);
    let body = format!("{SUMMARY}\n{definitions}\n{}", tables.collect::<Vec<_>>().join("\n"));
    subsection("How well the score gap predicts the expert's reading", &body)
}

fn title(set: &SetRecord) -> String {
    let name = row_name(&set.name);
    if name == set.name { format!("`{name}`") } else { name }
}

fn set_table(set: &SetRecord, margins: [f64; 3]) -> String {
    let rows: Vec<Vec<String>> = (0..GAP_BANDS.len())
        .map(|band| {
            let mut cells = vec![band_name(band), offered(band, margins)];
            cells.extend((0..CALIBRATION_LISTS.len()).flat_map(|list| band_cells(set, list, band)));
            cells
        })
        .collect();
    table(&HEADER, &rows)
}

/// Says whether a band is within the offer margin, naming the lists it is offered in when they differ.
fn offered(band: usize, margins: [f64; 3]) -> String {
    let within = margins.map(|margin| GAP_BANDS[band] as f64 <= margin);
    match within {
        [true, true, true] => "yes".into(),
        [false, false, false] => "no".into(),
        _ => {
            let names = ["whole readings", "keys", "chords"].into_iter().zip(within);
            names.filter(|(_, is_within)| *is_within).map(|(n, _)| n).collect::<Vec<_>>().join(", ")
        }
    }
}

/// Names a band of gap, such as "1–2" for the gaps above 1 up to 2.
fn band_name(band: usize) -> String {
    match band {
        0 => "0".into(),
        _ => format!("{}–{}", GAP_BANDS[band - 1], GAP_BANDS[band]),
    }
}

fn band_cells(set: &SetRecord, list: usize, band: usize) -> [String; 2] {
    let Some(calibration): Option<&Calibration> = set.calibration.as_ref() else {
        return [String::new(), String::new()];
    };
    let counts = &calibration.lists[list];
    let per_frame = counts.readings[band] as f64 / calibration.frames.max(1) as f64;
    [format!("{per_frame:.2}"), share(counts.matching[band], counts.readings[band])]
}

pub fn render_spans(sets: &[&SetRecord]) -> String {
    let mut header = vec!["set".to_string(), "spans".to_string()];
    header.extend(MARGINS.iter().map(|m| format!("margin {m}")));
    let row = |set: &&SetRecord| {
        let cells = set.interpretive_spans.as_ref().map_or(vec![], span_cells);
        std::iter::once(row_name(&set.name)).chain(cells).collect()
    };
    let rows: Vec<Vec<String>> = sets.iter().map(row).collect();
    let body = format!(
        "{SPANS_INTRODUCTION}\n{}",
        table(&header.iter().map(String::as_str).collect::<Vec<_>>(), &rows)
    );
    subsection("Spans marked as open to interpretation", &body)
}

fn span_cells(spans: &InterpretiveSpans) -> Vec<String> {
    let shares = spans.marked.iter().map(|&marked| percent(marked as f64 / spans.spans.max(1) as f64));
    std::iter::once(spans.spans.to_string()).chain(shares).collect()
}
