use super::*;
use crate::engine::hypothesis::Hypothesis;
use crate::engine::model::{ChordHypothesis, ChordHypothesisId, Function, KeyHypothesisId};
use crate::engine::pending::{PendingChordHypothesisId, Proposed};
use crate::engine::test_layers::chord_segment;
use crate::pitch::tpc_from_name;
use crate::theory::chord::{Chord, Quality};

fn key(tonic: &str) -> Key {
    Key::new(tpc_from_name(tonic).unwrap(), crate::theory::key::Mode::Major)
}

/// A pending hypothesis in the key on `tonic`, scoring `score`, reading the one pending chord hypothesis.
fn in_key(tonic: &str, score: f32) -> PendingKeyHypothesis {
    let none = KeyHypothesisId::NONE;
    let (unit, reads) = (Function::diatonic(key(tonic)), PendingChordHypothesisId::new(0));
    Hypothesis { parent: none, previous: none, reads, unit, score }
}

/// Pending hypotheses proposed in the beam and beside it, reading one chord hypothesis scoring zero.
fn pending(key: Vec<PendingKeyHypothesis>, detail: Vec<PendingKeyHypothesis>) -> Pending {
    let none = ChordHypothesisId::NONE;
    let unit = chord_segment(Chord::new(tpc_from_name("C").unwrap(), Quality::Major));
    let chord = ChordHypothesis { parent: none, previous: none, reads: 0, unit, score: 0.0 };
    Pending {
        chord: Proposed { hypotheses: vec![chord] },
        key: Proposed { hypotheses: key },
        detail: Proposed { hypotheses: detail },
    }
}

const BESIDE: KeyReserve = KeyReserve { mode: ReserveMode::Beside, margin: f32::INFINITY };

/// The beam keeps C (-1); pruning dropped C (-2) and G (-3); D (-4) is held beside the beam.
fn proposed() -> Pending {
    pending(vec![in_key("C", -1.0), in_key("C", -2.0), in_key("G", -3.0)], vec![in_key("D", -4.0)])
}

fn beam() -> Vec<PendingKeyHypothesis> {
    vec![in_key("C", -1.0)]
}

#[test]
fn the_reserve_holds_the_best_hypothesis_of_each_key_the_beam_lacks() {
    assert_eq!(select_reserve(&proposed(), &beam(), BESIDE), [(Level::Beam, 2), (Level::Detail, 0)]);
}

#[test]
fn the_reserve_leaves_out_keys_beyond_its_margin() {
    let reserve = KeyReserve { margin: 2.5, ..BESIDE };
    assert_eq!(select_reserve(&proposed(), &beam(), reserve), [(Level::Beam, 2)]);
}

#[test]
fn no_reserve_is_held_when_it_is_off() {
    assert!(select_reserve(&proposed(), &beam(), KeyReserve::OFF).is_empty());
}
