//! Offers, beside a first reading offered alone once the moment has settled, the key in which the same chord was
//! heard at the time: the best reading of the first reading's chord, with its inversion, in another key or
//! tonicization, among those offered two quarter notes after the moment, where the readings offered once settled
//! no longer hold it. Music heard since may lead the listener to hear a passage in a new key, but the key in
//! which they first heard a chord remains a way of hearing it: where a passage tonicizes or modulates is "not
//! clearly defined" (Kostka, Payne and Almén 2023, p. 298). The search revises an earlier hearing as a listener
//! reinterprets what they heard (Temperley 2001, pp. 206–207), and keeps only the interpretations so far that
//! hear the music since best, so the key heard at the time can drop out even where it is an expert's.
//! Only what is offered changes: the search, the reading ranked first at the end and the reading at the time
//! stay the same.

use super::offer_pool::OfferPool;
use super::probe_offers_relation::label_relation;
use super::runner::{EvalConfig, offered_holders};
use crate::engine::model::KeyHypothesisId;
use crate::heard::Heard;
use crate::theory::label::Label;

/// Returns the best reading of `first`'s chord in another key among the readings offered `config.recall_lag`
/// quarter notes after the moment, where readings are offered later than that and `first` is offered alone.
pub fn recalled_key_reading(
    heard: &Heard,
    config: &EvalConfig,
    first: &Label,
) -> Option<(KeyHypothesisId, Label)> {
    let then = heard.earlier(config.recall_lag?);
    let pool = OfferPool::heard(&then)?;
    let at_the_time = EvalConfig { recall_lag: None, ..config.clone() };
    let offered = offered_holders(&then, &pool, &at_the_time);
    offered.into_iter().find(|(_, label)| is_same_chord_in_another_key(label, first))
}

/// Trial (round 46): returns the best reading among those offered at the time that `R46_CHORD_RECALL` admits,
/// a comma-separated list of kinds.
pub fn recalled_chord_reading(
    heard: &Heard,
    config: &EvalConfig,
    offered_now: &[(KeyHypothesisId, Label)],
) -> Option<(KeyHypothesisId, Label)> {
    use crate::theory::chord::Quality;
    let kind = std::env::var("R46_CHORD_RECALL").ok()?;
    let first = &offered_now.first()?.1;
    let then = heard.earlier(config.recall_lag?);
    let pool = OfferPool::heard(&then)?;
    let at_the_time = EvalConfig { recall_lag: None, ..config.clone() };
    let offered = offered_holders(&then, &pool, &at_the_time);
    let admits = |label: &Label| {
        if offered_now.iter().any(|(_, l)| l == label) {
            return false;
        }
        let (layer, relation) = label_relation(label, first);
        let seventh = layer == "chord" && relation == "with or without the seventh";
        kind.split(',').any(|kind| match kind {
            "seventh" => seventh,
            "seventh-bass" => {
                seventh
                    && label.bass() == first.bass()
                    && !matches!(label.quality, Quality::MajorSeventh | Quality::MinorSeventh)
            }
            "triad-bass" => seventh && label.bass() == first.bass() && label.quality.triad().is_none(),
            "triad-no64" => {
                seventh
                    && label.bass() == first.bass()
                    && label.quality.triad().is_none()
                    && label.inversion != 2
            }
            "dom-bass" => {
                seventh
                    && label.bass() == first.bass()
                    && matches!(label.quality, Quality::DominantSeventh | Quality::DiminishedSeventh)
            }
            "bass64" => {
                layer == "chord"
                    && first.inversion == 2
                    && first.quality.triad().is_none()
                    && label.inversion == 0
                    && crate::pitch::pitch_class(label.root) == crate::pitch::pitch_class(first.bass())
            }
            "domlt" => {
                layer == "chord"
                    && label.bass() == first.bass()
                    && super::equivalence_rules::is_dominant_and_leading_tone_chord(label, first)
            }
            "inversion" => layer == "chord" && relation == "another inversion",
            "figure" => layer == "chord" && relation != "another root",
            "root" => layer == "chord" && relation == "another root",
            "chord" => layer == "chord",
            "any" => true,
            _ => false,
        })
    };
    offered.into_iter().find(|(_, label)| admits(label))
}

/// Reports whether a reading names the same chord, with the same bass, as `first` in another key or
/// tonicization.
fn is_same_chord_in_another_key(label: &Label, first: &Label) -> bool {
    label != first && label_relation(label, first).0 == "key"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::Key;

    /// The major triad on `root` in root position, in the major key on `tonic`.
    fn triad(tonic: &str, root: &str) -> Label {
        let key = Key::parse(tonic, "major").unwrap();
        let root = tpc_from_name(root).unwrap();
        Label::new(key, None, Chord::new(root, Quality::Major), root)
    }

    #[test]
    fn the_same_chord_in_another_key_is_recalled() {
        assert!(is_same_chord_in_another_key(&triad("G", "C"), &triad("C", "C")));
    }

    #[test]
    fn another_chord_in_the_same_key_is_not_recalled() {
        assert!(!is_same_chord_in_another_key(&triad("C", "F"), &triad("C", "C")));
    }

    #[test]
    fn another_chord_in_another_key_is_not_recalled() {
        assert!(!is_same_chord_in_another_key(&triad("G", "D"), &triad("C", "C")));
    }
}
