//! The layer on which each class of disagreement is judged:
//! the readings that are compared are keys, chords or whole readings,
//! as the search offers them (see `bench::layer_offers`).

use super::disagreement_class::DisagreementClass;
use crate::bench::layer_offers::{ChordName, LayerOffers};
use crate::bench::metrics::is_rn_match;
use crate::engine::model::Reading;
use crate::theory::label::Label;

/// What part of a reading a class of disagreement compares.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClassLayer {
    /// The key alone, as the keys are offered by layer.
    Key,
    /// The chord alone (root, quality and inversion), as the chords are offered by layer.
    Chord,
    /// The whole reading, as the joint list offers it.
    Joint,
}

impl ClassLayer {
    pub fn name(self) -> &'static str {
        match self {
            ClassLayer::Key => "key",
            ClassLayer::Chord => "chord",
            ClassLayer::Joint => "joint list",
        }
    }

    /// Reports whether two labels give the same reading of the layer.
    pub fn is_same(self, a: &Label, b: &Label) -> bool {
        match self {
            ClassLayer::Key => a.key == b.key,
            ClassLayer::Chord => ChordName::of(a) == ChordName::of(b),
            ClassLayer::Joint => is_rn_match(a, b),
        }
    }

    /// Reports whether a reading proposed for a new segment gives the label's reading of the layer.
    /// A proposed reading has no bass yet, so the inversion is not compared.
    pub fn is_proposal_of(self, label: &Label, reading: &Reading) -> bool {
        let function = reading.function;
        let proposed = Label::new(function.key, function.tonicized, reading.chord, reading.chord.root);
        self.is_same(label, &Label { inversion: label.inversion, ..proposed })
    }

    /// Reports whether the label's reading of the layer is offered,
    /// given the joint list of whole readings and the readings offered by layer.
    pub fn is_offered(self, (joint, by_layer): (&[Label], &LayerOffers), label: &Label) -> bool {
        match self {
            ClassLayer::Key => by_layer.keys.contains(&label.key),
            ClassLayer::Chord => by_layer.chords.contains(&ChordName::of(label)),
            ClassLayer::Joint => joint.iter().any(|offered| is_rn_match(offered, label)),
        }
    }
}

impl DisagreementClass {
    /// Returns the layer on which the analysts of the class differ:
    /// the key, the chord, or only whole readings,
    /// which alone carry a tonicization and a chord's function in a key.
    pub fn layer(self) -> ClassLayer {
        match self {
            DisagreementClass::DifferentKeySameChord | DisagreementClass::TonicizationVsModulation => {
                ClassLayer::Key
            }
            DisagreementClass::Inversion
            | DisagreementClass::SeventhVsTriad
            | DisagreementClass::RootAThirdApart => ClassLayer::Chord,
            DisagreementClass::CadentialSixFour
            | DisagreementClass::AppliedVsDiatonic
            | DisagreementClass::Other => ClassLayer::Joint,
        }
    }
}

#[cfg(test)]
#[path = "class_layer_tests.rs"]
mod tests;
