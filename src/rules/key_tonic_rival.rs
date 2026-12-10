//! Keeps a triad's reading as the tonic of a key of its own
//! among the candidates for a chord opening there.

use super::sources::KOSTKA_PAYNE_ALMEN_2023;
use crate::engine::key_hooks::KeyHook;
use crate::engine::model::{Function, Reading};
use crate::engine::rule::{Citation, Hook, Rule, Topic};
use crate::score::slicing::Slice;
use crate::theory::chord::Quality;
use crate::theory::key::{Key, Mode};

pub const RULES: &[Rule] = &[Rule {
    id: "key.tonic_rival",
    location: concat!(file!(), ":", line!()),
    topic: Topic::Key,
    summary: "Where a candidate reading hears a major or minor triad as a degree of a key other \
              than its tonic, keep the triad's reading as the tonic of its own key as a rival \
              candidate, whichever of the two fits the slice better. Each diatonic major or minor \
              triad of a key names a closely related key to which the music may turn, so a \
              listener weighs that key on the merits of the music that follows.",
    citations: &[Citation {
        source: KOSTKA_PAYNE_ALMEN_2023,
        locator: "pp. 300–301 (the closely related keys are those of the diatonic major and minor triads of the home key)",
    }],
    principles: &[],
    explainers: &[],
    default_weight: 1.0,
    params: &[],
    hooks: &[Hook::Key(KeyHook::RivalCandidate(tonic_rival))],
}];

/// Returns the triad's reading as the tonic of its own key, for a triad heard as another degree.
fn tonic_rival(reading: &Reading, _: &Slice, _: &[f64]) -> Option<Reading> {
    let mode = match reading.chord.quality {
        Quality::Major => Mode::Major,
        Quality::Minor => Mode::Minor,
        _ => return None,
    };
    let own = Key::new(reading.chord.root, mode);
    if own == reading.function.key {
        return None;
    }
    Some(Reading { chord: reading.chord, function: Function::diatonic(own) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::Chord;

    fn tpc(name: &str) -> i32 {
        tpc_from_name(name).unwrap()
    }

    fn reading(root: &str, quality: Quality, key: Key) -> Reading {
        Reading { chord: Chord::new(tpc(root), quality), function: Function::diatonic(key) }
    }

    fn empty_slice() -> Slice {
        Slice {
            start: 0.0,
            duration: 1.0,
            notes: vec![],
            measure: 0,
            metric_level: 4,
            phrase: 0,
            key_signature: None,
            replaces_ending: None,
        }
    }

    #[test]
    fn a_mediant_has_its_own_minor_key_as_its_rival() {
        let iii = reading("G#", Quality::Minor, Key::new(tpc("E"), Mode::Major));
        let rival = tonic_rival(&iii, &empty_slice(), &[]);
        assert_eq!(rival.map(|r| r.function.key), Some(Key::new(tpc("G#"), Mode::Minor)));
    }

    #[test]
    fn a_tonic_triad_has_no_rival() {
        let tonic = reading("E", Quality::Major, Key::new(tpc("E"), Mode::Major));
        assert_eq!(tonic_rival(&tonic, &empty_slice(), &[]), None);
    }

    #[test]
    fn a_seventh_chord_has_no_rival() {
        let seventh = reading("B", Quality::DominantSeventh, Key::new(tpc("E"), Mode::Major));
        assert_eq!(tonic_rival(&seventh, &empty_slice(), &[]), None);
    }
}
