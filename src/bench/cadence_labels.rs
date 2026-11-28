//! Loads a piece's cadence labels or phrase endings, placed on the score's timeline.

use super::groundtruth::load_harmonies;
use super::manifest::ManifestPiece;
use crate::cadence::CadenceKind;
use crate::score::model::{Offset, Score};
use crate::theory::key::Key;
use std::path::Path;

/// What a piece's labels say about its cadences.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CadenceSource {
    /// Cadences labeled by type, by DCML's annotators.
    Dcml,
    /// Phrase endings, without a cadence type.
    PhraseEnds,
}

/// A labeled cadence or phrase ending.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CadenceLabel {
    pub time: Offset,
    /// The cadence's type, or `None` for a phrase ending.
    pub kind: Option<CadenceKind>,
    /// The key of the chord on which it arrives: the key it tonicizes, if any, or else its key.
    pub key: Option<Key>,
}

/// The cadence labels of a piece, from the first file that carries them:
/// a DCML analysis if the piece has one, or else the main analysis.
pub struct CadenceLabels {
    pub source: CadenceSource,
    pub labels: Vec<CadenceLabel>,
}

/// Loads the piece's cadence labels, or returns `None` when it has none.
pub fn load_cadence_labels(
    root: &Path,
    entry: &ManifestPiece,
    score: &Score,
) -> Result<Option<CadenceLabels>, String> {
    let Some(path) = entry.cadences.get("DCML").or_else(|| entry.cadences.get("main")) else {
        return Ok(None);
    };
    let harmonies = load_harmonies(&root.join(path), score)?;
    let label = |h: &super::groundtruth::PlacedHarmony| {
        let kind = h.cadence.as_deref().and_then(CadenceKind::parse);
        (kind.is_some() || h.is_phrase_end).then(|| CadenceLabel {
            time: h.time,
            kind,
            key: h.label.map(|l| l.reference_key()),
        })
    };
    let labels: Vec<CadenceLabel> = harmonies.iter().filter_map(label).collect();
    let source =
        if labels.iter().any(|l| l.kind.is_some()) { CadenceSource::Dcml } else { CadenceSource::PhraseEnds };
    Ok(Some(CadenceLabels { source, labels }))
}
