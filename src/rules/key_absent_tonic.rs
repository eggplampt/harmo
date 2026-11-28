//! Rules about key areas whose tonic chord never sounds.

use super::key_confirmation::{is_tonic, is_tonic_reading};
use super::sources::{BURSTEIN_STRAUS_2016, KOSTKA_PAYNE_ALMEN_2023, TEMPERLEY_2001};
use crate::engine::key_contexts::{KeyDepartureContext, KeyHistory, KeyTransitionContext};
use crate::engine::key_hooks::KeyHook;
use crate::engine::rule::{Citation, Hook, Param, Rule, Topic};
use crate::theory::key::Key;

pub const RULES: &[Rule] = &[
    Rule {
        id: "key.absent_tonic",
        topic: Topic::Key,
        summary: "Prefer not to leave a key area in which the key's tonic chord never sounded, in any \
                  inversion. A key is established by its tonic; an area that holds only other chords \
                  of the key, such as a prolonged dominant or leading-tone chord, is better heard as \
                  applied chords within the surrounding key, whose goal chord may never arrive. A \
                  share of the cost is charged as each area opens, since its tonic has not yet \
                  sounded; `key.sounded_tonic` returns that share when the tonic arrives, and leaving \
                  the area charges the rest only if the tonic never came.",
        citations: &[
            Citation {
                source: BURSTEIN_STRAUS_2016,
                locator: "p. 152 (the I chord has a Tonic function and establishes tonal repose)",
            },
            Citation {
                source: BURSTEIN_STRAUS_2016,
                locator: "p. 374 (a tonicization treats a harmony other than I briefly as a tonic; a modulation is long and substantial and confirmed with a cadence)",
            },
            Citation {
                source: KOSTKA_PAYNE_ALMEN_2023,
                locator: "p. 286 (secondary dominants may resolve deceptively, so the chord they tonicize need not follow)",
            },
        ],
        default_weight: 1.0,
        params: &[PROVISIONAL_SHARE],
        hook: Hook::Key(KeyHook::Departure(absent_tonic)),
    },
    Rule {
        id: "key.sounded_tonic",
        topic: Topic::Key,
        summary: "Return the share of `key.absent_tonic` charged when a key area opened, as the area's \
                  tonic chord first sounds, in any inversion. An area that opens on its tonic is \
                  repaid at once. A listener's analysis at each moment is the best analysis of the \
                  music heard so far, so an area lacks its tonic until the tonic is heard. The \
                  piece's first key area is charged too, as the piece opens; that charge is the same \
                  for every reading, so it is left out. The weight is the provisional share of \
                  `key.absent_tonic`'s weight.",
        citations: &[
            Citation {
                source: BURSTEIN_STRAUS_2016,
                locator: "p. 152 (the I chord has a Tonic function and establishes tonal repose)",
            },
            Citation {
                source: TEMPERLEY_2001,
                locator: "pp. 205–206, 214 (at each moment the preferred analysis is the best analysis of what has been heard; provisional key sections may later be revised)",
            },
        ],
        default_weight: 0.0,
        params: &[],
        hook: Hook::Key(KeyHook::Transition(sounded_tonic)),
    },
];

/// The share of the cost charged as a key area opens rather than when it is left.
const PROVISIONAL_SHARE: Param = Param {
    index: 0,
    name: "provisional_share",
    default: 0.0,
    unit: "fraction of the weight",
    provenance: "chosen: no source says when an area without its tonic should cost; 0 charges only on leaving",
};

fn absent_tonic(context: &KeyDepartureContext, params: &[f64]) -> f32 {
    let share = PROVISIONAL_SHARE.read(params) as f32;
    let left =
        if has_sounded_tonic(context.history, context.previous.function.key) { 0.0 } else { 1.0 - share };
    -(share + left)
}

/// Scores 1 when a new segment brings the first tonic chord of its key area.
fn sounded_tonic(context: &KeyTransitionContext, _: &[f64]) -> f32 {
    let key = context.next.function.key;
    let opens_area = context.previous.is_none_or(|previous| previous.function.key != key);
    let is_first_tonic = || opens_area || !has_sounded_tonic(context.history, key);
    if is_tonic_reading(context.next) && is_first_tonic() { 1.0 } else { 0.0 }
}

/// Reports whether the tonic chord sounded in the area in `key` that the history ends with.
fn has_sounded_tonic(history: KeyHistory, key: Key) -> bool {
    history.segments().take_while(|s| s.function.key == key).any(|s| is_tonic(&s))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::model::{Function, KeySegment, Reading};
    use crate::engine::test_layers::{history_after, key_segment, path_of};
    use crate::pitch::tpc_from_name;
    use crate::score::slicing::Slice;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::{Key, Mode};

    /// Returns a segment of a major triad, read diatonically in a major key.
    fn segment(&(key, root): &(&str, &str)) -> KeySegment {
        let key = Key::new(tpc_from_name(key).unwrap(), Mode::Major);
        let chord = Chord::new(tpc_from_name(root).unwrap(), Quality::Major);
        key_segment(Reading { chord, function: Function::diatonic(key) })
    }

    fn slice() -> Slice {
        let (start, duration, notes, measure, metric_level, phrase) = (0.0, 1.0, vec![], 0, 0, 0);
        Slice { start, duration, notes, measure, metric_level, phrase, key_signature: None }
    }

    /// Scores leaving the key of the last of a path of segments, each given as (key, chord root).
    fn depart(chords: &[(&str, &str)]) -> f32 {
        depart_with_share(chords, 0.0)
    }

    /// Scores leaving the key of the last of a path of segments, as `depart` does,
    /// with the given provisional share.
    fn depart_with_share(chords: &[(&str, &str)], share: f64) -> f32 {
        let (path, slice) = (path_of(&chords.iter().map(segment).collect::<Vec<_>>()), slice());
        let history = history_after(&path, &[]);
        let previous = path.segment(history.last);
        absent_tonic(&KeyDepartureContext { previous: &previous, slice: &slice, history }, &[share])
    }

    /// Scores opening a segment of the given (key, chord root) after a path of segments.
    fn open(chords: &[(&str, &str)], next: (&str, &str)) -> f32 {
        let (path, slice) = (path_of(&chords.iter().map(segment).collect::<Vec<_>>()), slice());
        let history = history_after(&path, &[]);
        let (previous, next) = (path.segment(history.last), segment(&next).reading());
        sounded_tonic(
            &KeyTransitionContext { previous: Some(&previous), next: &next, slice: &slice, history },
            &[],
        )
    }

    #[test]
    fn leaving_an_area_without_its_tonic_costs() {
        assert_eq!(depart(&[("C", "C"), ("G", "D"), ("G", "D")]), -1.0);
    }

    #[test]
    fn leaving_an_area_that_sounded_its_tonic_is_free() {
        assert_eq!(depart(&[("C", "C"), ("G", "D"), ("G", "G"), ("G", "C")]), 0.0);
    }

    #[test]
    fn a_tonic_chord_before_the_area_does_not_count() {
        assert_eq!(depart(&[("G", "G"), ("C", "C"), ("G", "D")]), -1.0);
    }

    #[test]
    fn leaving_an_area_that_sounded_its_tonic_charges_the_share_for_the_area_entered() {
        assert_eq!(depart_with_share(&[("C", "C"), ("G", "D"), ("G", "G")], 0.25), -0.25);
    }

    #[test]
    fn leaving_an_area_without_its_tonic_costs_the_whole_weight_whatever_the_share() {
        assert_eq!(depart_with_share(&[("C", "C"), ("G", "D")], 0.25), -1.0);
    }

    #[test]
    fn the_first_tonic_of_an_area_is_repaid() {
        assert_eq!(open(&[("C", "C"), ("G", "D")], ("G", "G")), 1.0);
    }

    #[test]
    fn a_later_tonic_of_an_area_is_not_repaid() {
        assert_eq!(open(&[("C", "C"), ("G", "G"), ("G", "D")], ("G", "G")), 0.0);
    }

    #[test]
    fn an_area_that_opens_on_its_tonic_is_repaid_at_once() {
        assert_eq!(open(&[("C", "C"), ("C", "G")], ("G", "G")), 1.0);
    }

    #[test]
    fn a_chord_other_than_the_tonic_is_not_repaid() {
        assert_eq!(open(&[("C", "C")], ("G", "D")), 0.0);
    }
}
