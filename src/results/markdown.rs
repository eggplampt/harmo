//! Renders a results record as the Markdown document RESULTS.md.

use super::markdown_accuracy::render_accuracy;
use super::markdown_agreement::render_agreement;
use super::markdown_cadences::render_cadences;
use super::markdown_details::render_details;
use super::markdown_errors::render_errors;
use super::markdown_header::{TITLE, render_reading_guide, render_run};
use super::markdown_listener::render_listener;
use super::markdown_overview::render_overview;
use super::markdown_phrases::render_phrases;
use super::markdown_practical::render_practical;
use super::markdown_summary::render_summary;
use super::markdown_surface::render_surface;
use super::record::ResultsRecord;

const LEFT_OUT: &str = "## What this document leaves out

- **Changes against an earlier run,** with their 95% intervals and the largest fall in any corpus: run `harmo bench --compare RUN.json` for those, since they need a second run to compare with.
- **Per-piece accuracy:** each `bench` run saves it in `runs/`.
- **Examples beyond the longest few,** and label pairs beyond the three most common of each kind: run `harmo diagnose` (or `--json`) for the full lists.
";

/// Renders every section: the overview and the guide to reading first, then the figures
/// from the broadest to the most detailed, and the run's circumstances last.
pub fn render(record: &ResultsRecord) -> String {
    let setting = |name: &str| record.header.settings.get(name).copied().unwrap_or(0.0);
    let margins = ["offer_margin", "key_offer_margin", "chord_offer_margin"].map(setting);
    let uncorrected = record.uncorrected.as_ref().map(|u| u.accuracy.as_slice());
    let sections = [
        TITLE.to_string(),
        render_overview(record),
        render_reading_guide(),
        render_summary(&record.accuracy),
        render_practical(&record.accuracy, record.judged.as_ref()),
        render_accuracy(&record.accuracy, uncorrected),
        render_agreement(&record.accuracy),
        render_errors(&record.diagnoses),
        render_surface(&record.accuracy),
        render_listener(&record.accuracy, margins),
        render_cadences(&record.cadences, &record.closure),
        render_phrases(&record.phrases),
        render_details(record),
        render_run(&record.header),
        LEFT_OUT.to_string(),
    ];
    sections.join("\n")
}
