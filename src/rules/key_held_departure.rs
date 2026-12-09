//! A rule about leaving the key held at a chord that still belongs to it.

use super::sources::KOSTKA_PAYNE_ALMEN_2023;
use crate::engine::key_contexts::{KeyDepartureContext, KeyTransitionContext};
use crate::engine::key_hooks::KeyHook;
use crate::engine::model::{KeyHypothesisId, Reading};
use crate::engine::provisional::{Provisional, share_param};
use crate::engine::rule::{Citation, Hook, Param, Rule, Topic};
use crate::memory::key_memory::{KeyHeld, KeyMemory};
use crate::score::slicing::Slice;
use crate::theory::chord::Quality;
use crate::theory::pivot::is_diatonic;

pub const RULES: &[Rule] = &[Rule {
    id: "key.held_departure",
    location: concat!(file!(), ":", line!()),
    topic: Topic::Key,
    summary: "Prefer not to leave the key held at a chord whose notes all belong to it, unless what \
              follows bears the change out: a chord that the old key lacks, or a cadence in the new \
              key. A share of the charge counts at the change and is repaid as soon \
              as the change is borne out; leaving the new area before then charges the rest.",
    citations: &[
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 299 (accidentals that distinguish the second key, and a cadence in it, as evidence of a modulation)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "pp. 303, 312 (the point of modulation is the first chord that functions more convincingly in the second key)",
        },
    ],
    principles: &[],
    default_weight: 0.25,
    params: &[PROVISIONAL_SHARE],
    hooks: &[Hook::Key(KeyHook::Transition(held_departure)), Hook::Key(KeyHook::Departure(area_left))],
}];

/// The share of the charge counted at the change, before what follows can bear it out.
const PROVISIONAL_SHARE: Param = share_param(
    0,
    1.0,
    "measured: memory revisit (no source says how much counts before the change is borne out; weight 0.25 at share 1 / 0.5 against none: tune alternatives unexplained -0.40 / -0.22, and share 0.5 gains about what weight 0.125 does)",
);

/// The weakest metric level at which a cadence's tonic may arrive, as in `key.cadential_confirmation`.
const STRONG_BEAT: u8 = 3;

/// What leaving the key held at one of its own chords costs, if nothing bears the change out.
const UNMOTIVATED: f32 = -1.0;

/// Counts the share of a change of key at a chord of the key held, and repays it as soon as what follows
/// bears the new area out.
fn held_departure(context: &KeyTransitionContext, params: &[f64]) -> f32 {
    if context.history.last == KeyHypothesisId::NONE {
        return 0.0;
    }
    let provisional = Provisional::from_param(&PROVISIONAL_SHARE, params);
    let memory = context.history.remembered();
    if context.departure().is_some() {
        let shared = is_diatonic(context.next.chord, memory.held.key);
        return if shared { provisional.counted(UNMOTIVATED) } else { 0.0 };
    }
    if memory.held.before.is_none() || was_borne_out(&memory.held) {
        return 0.0;
    }
    if bears_out(&memory, context.next, context.slice) { provisional.settled(UNMOTIVATED, 1.0) } else { 0.0 }
}

/// Charges the rest on leaving an area that nothing bore out.
fn area_left(context: &KeyDepartureContext, params: &[f64]) -> f32 {
    let held = context.history.remembered().held;
    if held.before.is_none() || was_borne_out(&held) {
        return 0.0;
    }
    Provisional::from_param(&PROVISIONAL_SHARE, params).settled(UNMOTIVATED, 0.0)
}

/// Reports whether the area held has been borne out: by a chord of its own or by a cadence.
fn was_borne_out(held: &KeyHeld) -> bool {
    let cadence = held.tonic_arrival.is_some_and(|level| level >= STRONG_BEAT) || held.six_four.is_some();
    held.own_chord_heard || cadence
}

/// Reports whether a reading opening on `slice` bears out the area held: a chord that the key before lacks,
/// a tonic arriving in a cadence, or a dominant resolving a cadential six-four.
fn bears_out(memory: &KeyMemory, next: &Reading, slice: &Slice) -> bool {
    let own = memory.held.before.is_some_and(|before| !is_diatonic(next.chord, before));
    let cadence = memory.tonic_arrives(next, slice).is_some_and(|level| level >= STRONG_BEAT);
    own || cadence || (memory.open.six_four.is_some() && is_dominant(next, memory))
}

fn is_dominant(next: &Reading, memory: &KeyMemory) -> bool {
    let (chord, function) = (next.chord, next.function);
    function.key == memory.held.key
        && function.tonicized.is_none()
        && chord.root == function.key.tonic + 1
        && matches!(chord.quality, Quality::Major | Quality::DominantSeventh)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::model::{Function, KeySegment};
    use crate::engine::test_layers::{history_after, key_segment, path_of, slice_of};
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::Chord;
    use crate::theory::key::{Key, Mode};

    /// A major triad on `root`, read diatonically in `key` major.
    fn reading(key: &str, root: &str) -> Reading {
        let key = Key::new(tpc_from_name(key).unwrap(), Mode::Major);
        Reading {
            chord: Chord::new(tpc_from_name(root).unwrap(), Quality::Major),
            function: Function::diatonic(key),
        }
    }

    fn segments(chords: &[(&str, &str)]) -> Vec<KeySegment> {
        chords.iter().map(|&(key, root)| key_segment(reading(key, root))).collect()
    }

    /// Scores moving, after a path of chords given as (key, root), to the next chord, with half the charge
    /// counted at the change.
    fn transition(chords: &[(&str, &str)], (key, root): (&str, &str)) -> f32 {
        let path = path_of(&segments(chords));
        let (history, next, slice) = (history_after(&path, &[]), reading(key, root), slice_of(0.0, &[]));
        let previous = path.segment(history.last);
        held_departure(
            &KeyTransitionContext { previous: Some(&previous), next: &next, slice: &slice, history },
            &[0.5],
        )
    }

    /// Scores leaving the key of the last of a path of chords, with half the charge counted at the change.
    fn leaving(chords: &[(&str, &str)]) -> f32 {
        let path = path_of(&segments(chords));
        let (history, slice) = (history_after(&path, &[]), slice_of(0.0, &[]));
        let previous = path.segment(history.last);
        area_left(&KeyDepartureContext { previous: &previous, slice: &slice, history }, &[0.5])
    }

    #[test]
    fn leaving_the_key_at_one_of_its_chords_counts_the_share() {
        assert_eq!(transition(&[("C", "C")], ("G", "G")), -0.5);
    }

    #[test]
    fn leaving_the_key_at_a_chord_it_lacks_costs_nothing() {
        assert_eq!(transition(&[("C", "C")], ("G", "D")), 0.0);
    }

    #[test]
    fn a_chord_the_old_key_lacks_repays_the_share() {
        assert_eq!(transition(&[("C", "C"), ("G", "G")], ("G", "D")), 0.5);
    }

    #[test]
    fn a_later_chord_of_its_own_repays_nothing_more() {
        assert_eq!(transition(&[("C", "C"), ("G", "G"), ("G", "D")], ("G", "D")), 0.0);
    }

    #[test]
    fn leaving_an_area_never_borne_out_charges_the_rest() {
        assert_eq!(leaving(&[("C", "C"), ("G", "G"), ("G", "C")]), -0.5);
    }

    #[test]
    fn leaving_an_area_borne_out_costs_nothing() {
        assert_eq!(leaving(&[("C", "C"), ("G", "G"), ("G", "D")]), 0.0);
    }
}
