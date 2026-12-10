//! Exact matches of labels, and the counts over the frames that two experts both label.

use super::layer_coverage::{LayerCoverage, LayerSummary};
use super::practice_explained::{PracticeExplained, PracticeSummary};
use super::shared_reading::SharedReading;
use crate::theory::label::Label;
use serde::{Deserialize, Serialize};

/// Reports which parts of two labels are the same, in this order: the key, the Roman numeral's degree (with the key
/// it is applied to), the chord's quality, its inversion, its root, all of these, and the chord (quality, inversion
/// and root) whatever the key.
pub fn feature_matches(a: &Label, b: &Label) -> [bool; 7] {
    let key = a.key == b.key;
    let degree = a.degree == b.degree && a.secondary == b.secondary;
    let quality = a.quality == b.quality;
    let inversion = a.inversion == b.inversion;
    let root = a.root == b.root;
    let chord = quality && inversion && root;
    [key, degree, quality, inversion, root, key && degree && chord, chord]
}

/// Reports whether a label is exactly another: the same key, Roman numeral, chord and inversion.
/// Against an expert's label, this is the verdict right.
pub fn is_exact_match(a: &Label, b: &Label) -> bool {
    feature_matches(a, b)[5]
}

/// Counts over the frames that two experts of a piece both label, summed over every pair of experts.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Agreement {
    pub frames: u64,
    /// Where the experts differ, how often both their readings are offered, with each layer offered on its own.
    pub layers: LayerCoverage,
    /// How much of the experts' difference each of several equivalences accounts for.
    pub practice: PracticeExplained,
    /// Where the experts give the same reading, how often a reading offered once settled keeps it.
    pub shared: SharedReading,
}

impl Agreement {
    pub fn merge(&mut self, other: &Agreement) {
        self.frames += other.frames;
        self.layers.merge(&other.layers);
        self.practice.merge(&other.practice);
        self.shared.merge(&other.shared);
    }

    pub fn summary(&self) -> AgreementSummary {
        AgreementSummary {
            layers: Some(self.layers.summary()),
            practice: Some(self.practice.summary()),
            shared: Some(self.shared.clone()),
        }
    }
}

/// The figures of a set over the frames that two experts both label. Older runs lack them, and runs saved before
/// the verdicts replaced the old measures hold figures by those measures as well, which are not read.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AgreementSummary {
    /// Where the experts differ, how often both their readings are offered, with each layer offered on its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layers: Option<LayerSummary>,
    /// How much of the experts' difference each of several equivalences accounts for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub practice: Option<PracticeSummary>,
    /// Where the experts give the same reading, how often a reading offered once settled keeps it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared: Option<SharedReading>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::Key;

    fn label(key: &str, root: &str, bass: &str) -> Label {
        let key = Key::parse(key, "major").unwrap();
        let chord = Chord::new(tpc_from_name(root).unwrap(), Quality::Major);
        Label::new(key, None, chord, tpc_from_name(bass).unwrap())
    }

    #[test]
    fn the_same_label_matches_exactly() {
        assert!(is_exact_match(&label("C", "G", "G"), &label("C", "G", "G")));
    }

    #[test]
    fn an_exact_match_requires_the_key() {
        assert!(!is_exact_match(&label("G", "G", "G"), &label("C", "G", "G")));
    }

    #[test]
    fn an_exact_match_requires_the_inversion() {
        assert!(!is_exact_match(&label("C", "G", "B"), &label("C", "G", "G")));
    }
}
