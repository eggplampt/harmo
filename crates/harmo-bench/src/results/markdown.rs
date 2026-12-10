//! Renders a results record as RESULTS.md: the figures are gathered and checked by `figures`, and the text
//! is in `markdown_text`.

use super::figures::Figures;
use super::markdown_text::document;
use super::record::ResultsRecord;

/// Renders RESULTS.md, or says which figure is missing or which sentence the figures no longer support.
pub fn render(record: &ResultsRecord) -> Result<String, String> {
    let figures = Figures::gather(record)?;
    figures.check()?;
    Ok(document(&figures))
}
