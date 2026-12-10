//! Decides whether the engine could produce a label's key alone, its chord alone, and the whole label.

use crate::bench::offer::layer::OfferLayer;
use crate::differences::producibility::{Gap, find_equivalent_gap, find_gap};
use harmo::engine::ruleset::RuleSet;
use harmo::score::slicing::Slice;
use harmo::theory::chord::{Chord, Quality};
use harmo::theory::key::all_keys;
use harmo::theory::label::Label;

/// Why the engine cannot produce each layer of a label, if it cannot.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayerGaps {
    pub key: Option<Gap>,
    pub chord: Option<Gap>,
    pub joint: Option<Gap>,
    /// The whole label's gap, unless the engine can produce a label that the equivalences count as the same.
    pub joint_or_equivalent: Option<Gap>,
}

impl LayerGaps {
    pub fn of(&self, layer: OfferLayer) -> Option<Gap> {
        match layer {
            OfferLayer::Key => self.key,
            OfferLayer::Chord => self.chord,
            OfferLayer::Joint => self.joint,
        }
    }
}

/// Returns why the engine cannot produce each layer of `label` on any of `slices`.
/// The key and the chord each count only the gaps that concern them alone.
pub fn find_layer_gaps(rules: &RuleSet, label: &Label, slices: &[Slice]) -> LayerGaps {
    LayerGaps {
        key: key_gap(rules, label, slices),
        chord: chord_gap(rules, label, slices),
        joint: find_gap(rules, label, slices),
        joint_or_equivalent: find_equivalent_gap(rules, label, slices),
    }
}

fn key_gap(rules: &RuleSet, label: &Label, slices: &[Slice]) -> Option<Gap> {
    if !all_keys().contains(&label.key) {
        return Some(Gap::KeyOutOfRange);
    }
    let is_proposed = |slice: &Slice| rules.key.propose(slice).contains(&label.key);
    (!slices.iter().any(is_proposed)).then_some(Gap::KeyNotProposed)
}

fn chord_gap(rules: &RuleSet, label: &Label, slices: &[Slice]) -> Option<Gap> {
    if label.quality == Quality::Other {
        return Some(Gap::UnknownQuality);
    }
    let chord = Chord::new(label.root, label.quality);
    let is_proposed = |index: usize| rules.chord.propose(slices, index).contains(&chord);
    (!(0..slices.len()).any(is_proposed)).then_some(Gap::NotProposed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use harmo::engine::ruleset::Weights;
    use harmo::pitch::tpc_from_name;
    use harmo::rules::default_rules;
    use harmo::score::slicing::SliceNote;
    use harmo::theory::key::Key;

    fn rules() -> RuleSet {
        RuleSet::new(default_rules(), &Weights::new()).unwrap()
    }

    fn slice(names: &[&str]) -> Slice {
        let note = |(i, name): (usize, &&str)| SliceNote {
            tpc: tpc_from_name(name).unwrap(),
            midi: 60 + i as i32,
            attacked: true,
            onset_level: 0,
            part: 0,
            melody: false,
        };
        let notes = names.iter().enumerate().map(note).collect();
        Slice {
            start: 0.0,
            duration: 1.0,
            notes,
            measure: 0,
            metric_level: 0,
            phrase: 0,
            key_signature: None,
            replaces_ending: None,
        }
    }

    /// A major chord on raised four in C major, which the key's vocabulary lacks.
    fn sharp_four() -> Label {
        let root = tpc_from_name("F#").unwrap();
        Label::new(Key::parse("C", "major").unwrap(), None, Chord::new(root, Quality::Major), root)
    }

    #[test]
    fn a_chord_outside_the_key_leaves_the_whole_label_unproducible() {
        let gaps = find_layer_gaps(&rules(), &sharp_four(), &[slice(&["F#", "A#", "C#"])]);
        assert_eq!(gaps.joint, Some(Gap::ChordNotInKey));
    }

    #[test]
    fn a_chord_outside_the_key_can_still_be_produced_as_a_chord() {
        let gaps = find_layer_gaps(&rules(), &sharp_four(), &[slice(&["F#", "A#", "C#"])]);
        assert_eq!(gaps.chord, None);
    }

    #[test]
    fn a_chord_missing_from_the_notes_is_not_proposed_as_a_chord() {
        let gaps = find_layer_gaps(&rules(), &sharp_four(), &[slice(&["C", "E"])]);
        assert_eq!(gaps.chord, Some(Gap::NotProposed));
    }
}
