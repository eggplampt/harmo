//! Rules about whether a key area was confirmed before the music leaves it.

use super::sources::{CAPLIN_2024, KOSTKA_PAYNE_ALMEN_2023, TEMPERLEY_2001};
use crate::engine::finding::{Bears, Finding, Recorder, Silent};
use crate::engine::key_contexts::{KeyCloseContext, KeyDepartureContext, KeyHistory};
use crate::engine::key_hooks::KeyHook;
use crate::engine::model::{KeySegment, Reading};
use crate::engine::rule::{Citation, Hook, Param, Principle, Rule, Topic};
use crate::score::slicing::Slice;
use crate::theory::chord::Quality;
use crate::theory::key::Key;

pub const RULES: &[Rule] = &[Rule {
    id: "key.unconfirmed_departure",
    location: concat!(file!(), ":", line!()),
    topic: Topic::Key,
    summary: "Prefer not to leave a key area that no cadence has confirmed. A key area is confirmed \
                  by a phrase ending (a fermata), a root-position V–I with the tonic on a strong beat, \
                  or a cadential six-four resolving to V; an area left unconfirmed is better heard as \
                  a tonicization within the surrounding key. A listener's analysis at each moment is \
                  the best analysis of the music heard so far, so an area counts as unconfirmed until \
                  its confirmation is heard: a share of the cost is charged as each area opens and \
                  repaid when a segment closes that confirms it (or at the end of the piece), and \
                  leaving the area charges the rest only if it is still unconfirmed. An area left \
                  unconfirmed therefore costs the full weight and a confirmed one nothing. The \
                  piece's first key area is exempt, since the opening establishes the main key: its \
                  charge as the piece opens is the same for every reading, so it is left out, and \
                  leaving it unconfirmed repays it.",
    citations: &[
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 299 (a cadential six-four or V in the new key as evidence of a modulation)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 316 (short modulations that return at once to the first key are better called tonicizations)",
        },
        Citation {
            source: CAPLIN_2024,
            locator: "p. 23 (the role of a cadential progression is to confirm a tonal center)",
        },
        Citation { source: CAPLIN_2024, locator: "p. 85 (a quick modulation confirmed by an IAC)" },
        Citation {
            source: TEMPERLEY_2001,
            locator: "pp. 205–206, 214 (at each moment the preferred analysis is the best analysis of what has been heard; provisional key sections may later be revised)",
        },
    ],
    principles: &[
        Principle {
            about: "unconfirmed_area",
            text: "A new key is confirmed by a cadence in it; a brief turn to a key that no cadence confirms is better heard as a tonicization within the first key.",
            citation: 1,
            pages: "p. 316",
        },
        Principle {
            about: "area_confirmed",
            text: "A cadence confirms the key it closes in.",
            citation: 2,
            pages: "p. 23",
        },
    ],
    default_weight: 0.5,
    params: &[STRONG_BEAT, PROVISIONAL_SHARE],
    hooks: &[Hook::Key(KeyHook::Departure(unconfirmed_departure)), Hook::Key(KeyHook::Close(confirmed_area))],
}];

/// The weakest metric level on which a cadential tonic may arrive (3 = mid-measure in duple meters).
pub(super) const STRONG_BEAT: Param = Param {
    index: 0,
    name: "strong_beat",
    default: 3.0,
    unit: "metric level",
    provenance: "chosen: 1a69a17, round 4 (as in key.cadential_confirmation); measured: sweeps/round7-constants.json, round 7 (2 / 4: tune full +0.01 / -0.05; kept)",
};

/// The share of the cost charged as a key area opens rather than when it is left.
const PROVISIONAL_SHARE: Param = Param {
    index: 1,
    name: "provisional_share",
    default: 0.5,
    unit: "fraction of the weight",
    provenance: "measured: 4f824a9, branch key-areas-provisional (no source says when an unconfirmed area should cost; 0 / 0.25 / 0.5 / 0.75 / 1: tune key now +0 / +0.31 / +0.47 / +0.55 / +0.56, full +0 / -0.01 / -0.01 / -0.08 / -0.14)",
};

fn unconfirmed_departure(context: &KeyDepartureContext, params: &[f64]) -> f32 {
    assess_departure(context, params, &mut Silent)
}

/// Scores leaving a key as `unconfirmed_departure` does, and records whether the key left was confirmed
/// and that the new key area opens unconfirmed.
pub fn assess_departure<R: Recorder>(context: &KeyDepartureContext, params: &[f64], recorder: &mut R) -> f32 {
    let share = PROVISIONAL_SHARE.read(params) as f32;
    let (key, strong_beat) = (context.previous.function.key, STRONG_BEAT.read(params) as u8);
    let (condition, left) = match find_confirmation(context.history, key, context.slice, strong_beat) {
        Confirmation::Confirmed => ("left_key_confirmed", 0.0),
        Confirmation::FirstArea => ("left_key_opened_piece", -share),
        Confirmation::Unconfirmed => ("left_key_unconfirmed", 1.0 - share),
    };
    let score = -(share + left);
    if R::ON {
        let finding = Finding::new("unconfirmed_area", score)
            .value("left", key.name())
            .condition(condition, Bears::Neither);
        recorder.record(finding);
    }
    score
}

fn confirmed_area(context: &KeyCloseContext, params: &[f64]) -> f32 {
    assess_confirmed_area(context, params, &mut Silent)
}

/// Repays the provisional share when the closing segment confirms a key area
/// that was unconfirmed when the segment opened, and records the confirmation.
pub fn assess_confirmed_area<R: Recorder>(
    context: &KeyCloseContext,
    params: &[f64],
    recorder: &mut R,
) -> f32 {
    let strong_beat = STRONG_BEAT.read(params) as u8;
    let Some(opening) = context.slices.first() else { return 0.0 };
    if !is_confirming(context, opening, strong_beat) {
        return 0.0;
    }
    let key = context.segment.function.key;
    let before = find_confirmation(context.history.earlier(), key, opening, strong_beat);
    let score =
        if matches!(before, Confirmation::Confirmed) { 0.0 } else { PROVISIONAL_SHARE.read(params) as f32 };
    if R::ON && score != 0.0 {
        recorder.record(Finding::new("area_confirmed", score).value("key", key.name()));
    }
    score
}

/// Reports whether the closing segment, which opened on `opening`, ends at a phrase ending
/// or at the end of the piece, or completes a cadence with the segment before it in the same key.
fn is_confirming(context: &KeyCloseContext, opening: &Slice, strong_beat: u8) -> bool {
    let (segment, slices) = (context.segment, context.history.slices);
    let ends_phrase = context.next_slice.is_none_or(|next| next.phrase != opening.phrase);
    let completes_cadence = |earlier: &KeySegment| {
        earlier.function.key == segment.function.key
            && (is_authentic_cadence(segment, earlier, slices, strong_beat)
                || is_cadential_six_four(segment, earlier))
    };
    ends_phrase || context.history.segments().nth(1).as_ref().is_some_and(completes_cadence)
}

/// Reports whether the key area in `key` that the history ends with was confirmed by the given slice.
pub(super) fn is_area_confirmed(history: KeyHistory, key: Key, slice: &Slice, strong_beat: u8) -> bool {
    matches!(find_confirmation(history, key, slice, strong_beat), Confirmation::Confirmed)
}

enum Confirmation {
    Confirmed,
    /// Unconfirmed, but the area opens the piece.
    FirstArea,
    Unconfirmed,
}

/// Walks back through the area in `key` that the history ends with, most recent segment first,
/// and stops at the first event that confirms it by the given slice.
/// A cadential tonic must arrive at `strong_beat` or a stronger metric level.
fn find_confirmation(history: KeyHistory, key: Key, slice: &Slice, strong_beat: u8) -> Confirmation {
    let slices = history.slices;
    let mut later: Option<KeySegment> = None;
    for segment in history.segments() {
        if segment.function.key != key {
            return Confirmation::Unconfirmed;
        }
        let is_confirming = |later: &KeySegment| {
            is_authentic_cadence(later, &segment, slices, strong_beat)
                || is_cadential_six_four(later, &segment)
        };
        if crosses_phrase_end(&segment, slices, slice) || later.as_ref().is_some_and(is_confirming) {
            return Confirmation::Confirmed;
        }
        later = Some(segment);
    }
    Confirmation::FirstArea
}

/// Reports whether a phrase ending falls between the segment's first slice and the given slice.
/// Phrase numbers never decrease,
/// so an area crosses a phrase end exactly when one of its segments does.
fn crosses_phrase_end(segment: &KeySegment, slices: &[Slice], slice: &Slice) -> bool {
    slices.get(segment.heard.start as usize).is_some_and(|start| start.phrase != slice.phrase)
}

/// Reports whether a root-position dominant is followed by a root-position tonic on a strong beat.
fn is_authentic_cadence(later: &KeySegment, earlier: &KeySegment, slices: &[Slice], strong_beat: u8) -> bool {
    is_cadential_tonic(later, slices, strong_beat) && is_dominant(earlier) && is_in_root_position(earlier)
}

/// Reports whether a tonic six-four is followed by a dominant.
fn is_cadential_six_four(later: &KeySegment, earlier: &KeySegment) -> bool {
    is_dominant(later) && is_tonic_six_four(earlier)
}

fn is_cadential_tonic(segment: &KeySegment, slices: &[Slice], strong_beat: u8) -> bool {
    let is_strong = slices.get(segment.heard.start as usize).is_some_and(|s| s.metric_level >= strong_beat);
    is_tonic(segment) && is_in_root_position(segment) && is_strong
}

fn is_tonic_six_four(segment: &KeySegment) -> bool {
    let key = segment.function.key;
    is_tonic(segment) && segment.heard.bass_tpc() == key.tonic + 1
}

/// Reports whether the segment is the tonic chord of its key, in any inversion.
pub fn is_tonic(segment: &KeySegment) -> bool {
    is_tonic_reading(&segment.reading())
}

/// Reports whether the reading is the tonic chord of its key, in any inversion.
pub fn is_tonic_reading(reading: &Reading) -> bool {
    reading.function.tonicized.is_none() && reading.chord.root == reading.function.key.tonic
}

fn is_dominant(segment: &KeySegment) -> bool {
    let (chord, function) = (segment.heard.chord, segment.function);
    function.tonicized.is_none()
        && chord.root == function.key.tonic + 1
        && matches!(chord.quality, Quality::Major | Quality::DominantSeventh)
}

fn is_in_root_position(segment: &KeySegment) -> bool {
    segment.heard.bass_tpc() == segment.heard.chord.root
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::bass::Bass;
    use crate::engine::model::{ChordSegment, Function};
    use crate::engine::ruleset::RuleSet;
    use crate::engine::test_layers::{history_after, key_segment, path_of};
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::Chord;
    use crate::theory::key::{Key, Mode};

    fn tpc(name: &str) -> i32 {
        tpc_from_name(name).unwrap()
    }

    fn reading(key: &str, root: &str, quality: Quality) -> Reading {
        let key = Key::new(tpc(key), Mode::Major);
        Reading { chord: Chord::new(tpc(root), quality), function: Function::diatonic(key) }
    }

    fn slice(metric_level: u8, phrase: usize) -> Slice {
        Slice {
            start: 0.0,
            duration: 1.0,
            notes: vec![],
            measure: 0,
            metric_level,
            phrase,
            key_signature: None,
            replaces_ending: None,
        }
    }

    /// Returns a one-slice segment given as (key, root, quality, bass).
    fn segment(&(key, root, quality, bass): &(&str, &str, Quality, &str)) -> KeySegment {
        let segment = key_segment(reading(key, root, quality));
        let bass = Bass { note: Some((40, tpc(bass))), ..Bass::default() };
        KeySegment { heard: ChordSegment { bass, ..segment.heard }, ..segment }
    }

    /// Scores leaving the key of the last of a path of segments,
    /// with slices at the given metric levels and phrases (one more slice than the path,
    /// for the new segment).
    fn depart(chords: &[(&str, &str, Quality, &str)], slices: &[Slice]) -> f32 {
        depart_with_share(chords, slices, 0.0)
    }

    /// Scores leaving the key of the last of a path of segments, as `depart` does,
    /// with the given provisional share.
    fn depart_with_share(chords: &[(&str, &str, Quality, &str)], slices: &[Slice], share: f64) -> f32 {
        let path = path_of(&chords.iter().map(segment).collect::<Vec<_>>());
        let history = history_after(&path, slices);
        let previous = path.segment(history.last);
        unconfirmed_departure(
            &KeyDepartureContext { previous: &previous, slice: &slices[chords.len()], history },
            &[STRONG_BEAT.default, share],
        )
    }

    /// Scores closing the last of a path of segments, which opens on the slice of its index.
    /// The piece ends after it when there is no slice beyond the path.
    fn close(chords: &[(&str, &str, Quality, &str)], slices: &[Slice]) -> f32 {
        let path = path_of(&chords.iter().map(segment).collect::<Vec<_>>());
        let history = history_after(&path, slices);
        let (segment, last) = (path.segment(history.last), chords.len() - 1);
        let (span, next_slice) = (&slices[last..chords.len()], slices.get(chords.len()));
        confirmed_area(
            &KeyCloseContext { segment: &segment, slices: span, next_slice, history },
            &RULES[0].default_params(),
        )
    }

    /// Returns what a key area confirmed by an authentic cadence costs, under the given weight:
    /// the share charged as it opens after a confirmed area in C, and the share repaid
    /// when its tonic closes.
    fn confirmed_area_cost(weight: f32) -> f32 {
        let overrides = [("key.unconfirmed_departure".to_string(), weight)].into_iter().collect();
        let rules = RuleSet::new(RULES.to_vec(), &overrides).unwrap();
        let chords =
            [("C", "G", MAJOR, "G"), ("C", "C", MAJOR, "C"), ("G", "D", MAJOR, "D"), ("G", "G", MAJOR, "G")];
        let (segments, slices) = (chords.iter().map(segment).collect::<Vec<_>>(), strong(5));
        let before = path_of(&segments[..2]);
        let history = history_after(&before, &slices);
        let previous = before.segment(history.last);
        let context = KeyDepartureContext { previous: &previous, slice: &slices[2], history };
        let entry: f32 = rules.key.score_departures(&context).iter().sum();
        let path = path_of(&segments);
        let history = history_after(&path, &slices);
        let tonic = path.segment(history.last);
        let context =
            KeyCloseContext { segment: &tonic, slices: &slices[3..4], next_slice: slices.get(4), history };
        entry + rules.key.score_close(&context)
    }

    fn strong(count: usize) -> Vec<Slice> {
        (0..count).map(|_| slice(4, 0)).collect()
    }

    const MAJOR: Quality = Quality::Major;

    #[test]
    fn leaving_an_uncadenced_area_costs() {
        let chords = [("C", "C", MAJOR, "C"), ("G", "D", MAJOR, "D"), ("G", "G", MAJOR, "B")];
        assert_eq!(depart(&chords, &strong(4)), -1.0);
    }

    #[test]
    fn leaving_an_area_confirmed_by_an_authentic_cadence_is_free() {
        let chords = [("C", "C", MAJOR, "C"), ("G", "D", MAJOR, "D"), ("G", "G", MAJOR, "G")];
        assert_eq!(depart(&chords, &strong(4)), 0.0);
    }

    #[test]
    fn authentic_cadence_with_the_tonic_on_a_weak_beat_does_not_confirm() {
        let chords = [("C", "C", MAJOR, "C"), ("G", "D", MAJOR, "D"), ("G", "G", MAJOR, "G")];
        let slices = [slice(4, 0), slice(4, 0), slice(1, 0), slice(4, 0)];
        assert_eq!(depart(&chords, &slices), -1.0);
    }

    #[test]
    fn leaving_an_area_confirmed_by_a_cadential_six_four_is_free() {
        let chords = [("C", "C", MAJOR, "C"), ("G", "G", MAJOR, "D"), ("G", "D", MAJOR, "D")];
        assert_eq!(depart(&chords, &strong(4)), 0.0);
    }

    #[test]
    fn leaving_an_area_after_a_fermata_is_free() {
        let chords = [("C", "C", MAJOR, "C"), ("G", "D", MAJOR, "D"), ("G", "G", MAJOR, "B")];
        let slices = [slice(4, 0), slice(4, 0), slice(4, 0), slice(4, 1)];
        assert_eq!(depart(&chords, &slices), 0.0);
    }

    #[test]
    fn leaving_the_first_area_of_the_piece_is_free() {
        let chords = [("G", "D", MAJOR, "D"), ("G", "G", MAJOR, "B")];
        assert_eq!(depart(&chords, &strong(3)), 0.0);
    }

    #[test]
    fn leaving_an_unconfirmed_area_costs_the_whole_weight_whatever_the_share() {
        let chords = [("C", "C", MAJOR, "C"), ("G", "D", MAJOR, "D"), ("G", "G", MAJOR, "B")];
        assert_eq!(depart_with_share(&chords, &strong(4), 0.5), -1.0);
    }

    #[test]
    fn leaving_a_confirmed_area_charges_the_share_for_the_area_entered() {
        let chords = [("C", "C", MAJOR, "C"), ("G", "D", MAJOR, "D"), ("G", "G", MAJOR, "G")];
        assert_eq!(depart_with_share(&chords, &strong(4), 0.5), -0.5);
    }

    #[test]
    fn leaving_the_unconfirmed_first_area_repays_its_share() {
        let chords = [("G", "D", MAJOR, "D"), ("G", "G", MAJOR, "B")];
        assert_eq!(depart_with_share(&chords, &strong(3), 0.5), 0.0);
    }

    #[test]
    fn closing_the_tonic_of_an_authentic_cadence_repays_the_share() {
        let chords = [("C", "C", MAJOR, "C"), ("G", "D", MAJOR, "D"), ("G", "G", MAJOR, "G")];
        assert_eq!(close(&chords, &strong(4)), PROVISIONAL_SHARE.default as f32);
    }

    #[test]
    fn a_second_cadence_does_not_confirm_the_area_again() {
        let chords = [
            ("C", "C", MAJOR, "C"),
            ("G", "D", MAJOR, "D"),
            ("G", "G", MAJOR, "G"),
            ("G", "D", MAJOR, "D"),
            ("G", "G", MAJOR, "G"),
        ];
        assert_eq!(close(&chords, &strong(6)), 0.0);
    }

    #[test]
    fn closing_a_segment_that_ends_a_phrase_repays_the_share() {
        let chords = [("C", "C", MAJOR, "C"), ("G", "D", MAJOR, "D")];
        let slices = [slice(4, 0), slice(4, 0), slice(4, 1)];
        assert_eq!(close(&chords, &slices), PROVISIONAL_SHARE.default as f32);
    }

    #[test]
    fn closing_a_segment_that_confirms_nothing_scores_nothing() {
        let chords = [("C", "C", MAJOR, "C"), ("G", "D", MAJOR, "D")];
        assert_eq!(close(&chords, &strong(3)), 0.0);
    }

    #[test]
    fn the_end_of_the_piece_repays_the_share() {
        let chords = [("C", "C", MAJOR, "C"), ("G", "D", MAJOR, "D")];
        assert_eq!(close(&chords, &strong(2)), PROVISIONAL_SHARE.default as f32);
    }

    #[test]
    fn retuning_the_weight_leaves_a_confirmed_area_free() {
        assert_eq!(confirmed_area_cost(2.0), 0.0);
    }
}
