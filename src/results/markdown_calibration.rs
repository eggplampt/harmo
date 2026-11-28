//! Renders how often the readings held at each score gap below the best are the main analyst's,
//! and how many spans `analyze` would mark as open to interpretation at several margins.

use super::markdown_table::{percent, share, table};
use super::set_names::row_name;
use crate::bench::calibration::{CALIBRATION_LISTS, Calibration, GAP_BANDS, ListCalibration};
use crate::bench::interpretive_spans::{InterpretiveSpans, MARGINS};
use crate::bench::report::SetRecord;

/// The sets whose calibration is given, in the order of their columns.
const CALIBRATED_SETS: [&str; 2] = ["tune", "agreement-tune"];

/// The sets given a row in the table of marked spans.
const SPAN_SETS: [&str; 4] = ["anet-test", "tune", "agreement", "agreement-tune"];

const INTRODUCTION: &str = "## How far the score gap predicts the analyst's reading

For every frame that the main analyst labels, these tables take the distinct readings of its slice held in the beam two quarter notes later, out to a score gap of 8 below the best, with no limit on their number. A whole reading's **gap** is the best score of the beam minus the best score of a hypothesis holding it; a key's or a chord's is its shortfall, as in the offered-by-layer figures. Each row is a band of gap: 0 alone, then each band from just above the previous one up to and including its own upper end. **Per frame** is the mean number of readings in the band at a frame, and **match** the share of them that are the main analyst's reading (the whole Roman numeral, the key, or the chord's root, quality and inversion). **Offered** marks the bands within the current offer margin; the joint list also offers at most four whole readings, so it may leave out readings of those bands, which the by-layer lists offer up to four of each.
";

const SPANS_INTRODUCTION: &str = "### Spans marked as open to interpretation

`harmo analyze` marks a span of the top reading with `?` when the readings offered for its first slice, as the joint list, include one other than its own. This table gives the share of the top reading's spans that would be marked at several offer margins, with the offer count unchanged. The current margin is given with the search settings above.
";

pub fn render_calibration(sets: &[SetRecord], margins: [f64; 3]) -> String {
    let calibrated: Vec<&SetRecord> =
        CALIBRATED_SETS.iter().filter_map(|name| sets.iter().find(|s| s.name == *name)).collect();
    let tables: Vec<String> = CALIBRATION_LISTS
        .iter()
        .enumerate()
        .map(|(list, name)| {
            format!("### {}\n\n{}", title(name), list_table(&calibrated, list, margins[list]))
        })
        .collect();
    format!("{INTRODUCTION}\n{}\n{SPANS_INTRODUCTION}\n{}", tables.join("\n"), spans_table(sets))
}

fn title(list: &str) -> &'static str {
    match list {
        "joint" => "Whole readings",
        "key" => "Keys",
        _ => "Chords",
    }
}

fn list_table(sets: &[&SetRecord], list: usize, margin: f64) -> String {
    let names: Vec<String> = sets.iter().map(|s| row_name(&s.name)).collect();
    let mut header: Vec<String> = vec!["gap".into(), "offered".into()];
    header.extend(names.iter().flat_map(|n| [format!("per frame, {n}"), format!("match, {n}")]));
    let rows: Vec<Vec<String>> = (0..GAP_BANDS.len())
        .map(|band| {
            let mut cells =
                vec![band_name(band), if GAP_BANDS[band] as f64 <= margin { "yes" } else { "no" }.into()];
            cells.extend(sets.iter().flat_map(|s| band_cells(s.calibration.as_ref(), list, band)));
            cells
        })
        .collect();
    table(&header.iter().map(String::as_str).collect::<Vec<_>>(), &rows)
}

/// Names a band of gap, such as "1–2" for the gaps above 1 up to 2.
fn band_name(band: usize) -> String {
    match band {
        0 => "0".into(),
        _ => format!("{}–{}", GAP_BANDS[band - 1], GAP_BANDS[band]),
    }
}

fn band_cells(calibration: Option<&Calibration>, list: usize, band: usize) -> [String; 2] {
    let Some(calibration) = calibration else {
        return [String::new(), String::new()];
    };
    let counts: &ListCalibration = &calibration.lists[list];
    let per_frame = counts.readings[band] as f64 / calibration.frames.max(1) as f64;
    [format!("{per_frame:.2}"), share(counts.matching[band], counts.readings[band])]
}

fn spans_table(sets: &[SetRecord]) -> String {
    let mut header = vec!["set".to_string(), "spans".to_string()];
    header.extend(MARGINS.iter().map(|m| format!("margin {m}")));
    let row = |set: &SetRecord| {
        let cells = set.interpretive_spans.as_ref().map_or(vec![], span_cells);
        std::iter::once(row_name(&set.name)).chain(cells).collect()
    };
    let rows: Vec<Vec<String>> =
        SPAN_SETS.iter().filter_map(|name| sets.iter().find(|s| s.name == *name)).map(row).collect();
    table(&header.iter().map(String::as_str).collect::<Vec<_>>(), &rows)
}

fn span_cells(spans: &InterpretiveSpans) -> Vec<String> {
    let shares = spans.marked.iter().map(|&marked| percent(marked as f64 / spans.spans.max(1) as f64));
    std::iter::once(spans.spans.to_string()).chain(shares).collect()
}
