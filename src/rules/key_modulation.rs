//! Rules about changes of key.

use super::sources::{KOSTKA_PAYNE_ALMEN_2023, TEMPERLEY_2001};
use crate::engine::key_contexts::{KeyCloseContext, KeyDepartureContext, KeyHistory, KeyTransitionContext};
use crate::engine::key_hooks::KeyHook;
use crate::engine::rule::{Citation, Hook, Param, Rule, Topic};
use crate::theory::key::Key;

pub const RULES: &[Rule] = &[
    Rule {
        id: "key.modulation",
        topic: Topic::Key,
        summary: "Prefer to stay in the same key from one chord to the next.",
        citations: &[
            Citation { source: TEMPERLEY_2001, locator: "p. 188 (KPR 2, Modulation Rule)" },
            Citation { source: KOSTKA_PAYNE_ALMEN_2023, locator: "p. 298 (modulation and tonicization)" },
        ],
        default_weight: 1.0,
        params: &[],
        hook: Hook::Key(KeyHook::Transition(modulation)),
    },
    Rule {
        id: "key.area_duration",
        topic: Topic::Key,
        summary: "Prefer key areas that last. Leaving a key that has lasted less than four quarter-note \
                  measures costs in proportion to the shortfall; briefer areas are better heard as \
                  tonicizations. A share of the cost is charged in full as each area opens, \
                  since it has not yet lasted at all; `key.lasting_area` returns that share as the \
                  area lasts, and leaving the area charges the rest of the shortfall.",
        citations: &[Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 299 (the length of time spent in the new key area as evidence of modulation)",
        }],
        default_weight: 0.1875,
        params: &[ESTABLISHED_AREA, PROVISIONAL_SHARE],
        hook: Hook::Key(KeyHook::Departure(area_duration)),
    },
    Rule {
        id: "key.lasting_area",
        topic: Topic::Key,
        summary: "Return the share of `key.area_duration` charged when a key area opened, as the area \
                  lasts: each segment that closes in the area returns its duration's part of the \
                  four quarter-note measures, until the area is established. A listener's analysis at \
                  each moment is the best analysis of the music heard so far, so an area has lasted \
                  only as long as has been heard. An area still open at the end of the piece is \
                  repaid in full, since it is never left. The piece's first key area is charged too, \
                  as the piece opens; that charge is the same for every reading, so it is left out. \
                  The weight is the provisional share of `key.area_duration`'s weight.",
        citations: &[
            Citation {
                source: KOSTKA_PAYNE_ALMEN_2023,
                locator: "p. 299 (the length of time spent in the new key area as evidence of modulation)",
            },
            Citation {
                source: TEMPERLEY_2001,
                locator: "pp. 205–206, 214 (at each moment the preferred analysis is the best analysis of what has been heard; provisional key sections may later be revised)",
            },
        ],
        default_weight: 0.0,
        params: &[ESTABLISHED_AREA],
        hook: Hook::Key(KeyHook::Close(lasting_area)),
    },
];

/// The duration at which a key area is long enough to cost nothing when it ends.
const ESTABLISHED_AREA: Param = Param {
    index: 0,
    name: "established_area",
    default: 16.0,
    unit: "quarter notes",
    provenance: "chosen: 4e0fbe2, round 1 (four measures of common time; Kostka, Payne and Almen 2023, p. 299, name the time spent in the new key as evidence but give no length); measured: sweeps/round7-constants.json, round 7 (4 / 8 / 12 / 24 / 32: tune RN -0.03 / -0.03 / +0.01 / -0.00 / +0.02; kept)",
};

/// The share of the cost charged as a key area opens rather than when it is left.
const PROVISIONAL_SHARE: Param = Param {
    index: 1,
    name: "provisional_share",
    default: 0.0,
    unit: "fraction of the weight",
    provenance: "chosen: no source says when a brief area should cost; 0 charges only on leaving",
};

fn modulation(context: &KeyTransitionContext, _: &[f64]) -> f32 {
    match context.previous {
        Some(previous) if previous.function.key != context.next.function.key => -1.0,
        _ => 0.0,
    }
}

fn area_duration(context: &KeyDepartureContext, params: &[f64]) -> f32 {
    let (share, established) = (PROVISIONAL_SHARE.read(params), ESTABLISHED_AREA.read(params));
    let area = area_heard(context.history, context.previous.function.key, established);
    let shortfall = (1.0 - area / established).max(0.0);
    -((share + (1.0 - share) * shortfall) as f32)
}

/// Scores the part of an established area that the closing segment adds to its key area.
/// At the end of the piece the area counts as established.
fn lasting_area(context: &KeyCloseContext, params: &[f64]) -> f32 {
    let established = ESTABLISHED_AREA.read(params);
    let before = area_heard(context.history.earlier(), context.segment.function.key, established);
    let lasted = if context.next_slice.is_some() { context.segment.heard.duration } else { established };
    let after = (before + lasted).min(established);
    ((after - before.min(established)) / established) as f32
}

/// Sums the durations of the latest segments in the given key,
/// stopping once the area is established, since a longer area costs no more.
fn area_heard(history: KeyHistory, key: Key, established: f64) -> f64 {
    let mut area = 0.0;
    for segment in history.segments().take_while(|s| s.function.key == key) {
        area += segment.heard.duration;
        if area >= established {
            break;
        }
    }
    area
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::layers::Layers;
    use crate::engine::model::{ChordSegment, Function, KeySegment, Reading};
    use crate::engine::test_layers::{history_after, key_segment, path_of};
    use crate::pitch::tpc_from_name;
    use crate::score::slicing::Slice;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::Mode;

    fn reading(tonic: &str) -> Reading {
        let tpc = tpc_from_name(tonic).unwrap();
        let chord = Chord::new(tpc, Quality::Major);
        Reading { chord, function: Function::diatonic(Key::new(tpc, Mode::Major)) }
    }

    /// Returns the path of one tonic triad segment per (tonic, duration).
    fn path(segments: &[(&str, f64)]) -> Layers {
        let segment = |&(tonic, duration): &(&str, f64)| {
            let segment = key_segment(reading(tonic));
            KeySegment { heard: ChordSegment { duration, ..segment.heard }, ..segment }
        };
        path_of(&segments.iter().map(segment).collect::<Vec<_>>())
    }

    fn heard(segments: &[(&str, f64)]) -> f64 {
        area_heard(history_after(&path(segments), &[]), reading("C").function.key, 16.0)
    }

    fn slice() -> Slice {
        let (start, duration, notes, measure, metric_level, phrase) = (0.0, 1.0, vec![], 0, 0, 0);
        Slice { start, duration, notes, measure, metric_level, phrase, key_signature: None }
    }

    /// Scores leaving the key of the given segments.
    fn leaving(segments: &[(&str, f64)]) -> f32 {
        leaving_with_share(segments, 0.0)
    }

    /// Scores leaving the key of the given segments, as `leaving` does, with the given provisional share.
    fn leaving_with_share(segments: &[(&str, f64)], share: f64) -> f32 {
        let (path, slice) = (path(segments), slice());
        let history = history_after(&path, &[]);
        let context = KeyDepartureContext { previous: &path.segment(history.last), slice: &slice, history };
        area_duration(&context, &[ESTABLISHED_AREA.default, share])
    }

    /// Scores closing the last of the given segments, before another slice or at the end of the piece.
    fn closing(segments: &[(&str, f64)], is_end: bool) -> f32 {
        let path = path(segments);
        let slices = vec![slice(); segments.len() + 1];
        let history = history_after(&path, &slices);
        let (segment, last) = (path.segment(history.last), segments.len() - 1);
        let next_slice = (!is_end).then(|| &slices[segments.len()]);
        let context =
            KeyCloseContext { segment: &segment, slices: &slices[last..last + 1], next_slice, history };
        lasting_area(&context, &RULES[2].default_params())
    }

    #[test]
    fn area_heard_sums_the_latest_segments_in_the_key() {
        assert_eq!(heard(&[("G", 4.0), ("C", 2.0), ("C", 3.0)]), 5.0);
    }

    #[test]
    fn area_heard_stops_once_the_area_is_established() {
        assert_eq!(heard(&[("C", 10.0), ("C", 10.0), ("C", 10.0)]), 20.0);
    }

    #[test]
    fn leaving_a_brief_area_costs_its_shortfall() {
        assert_eq!(leaving(&[("C", 4.0)]), -0.75);
    }

    #[test]
    fn leaving_an_established_area_costs_nothing() {
        assert_eq!(leaving(&[("C", 10.0), ("C", 10.0)]), 0.0);
    }

    #[test]
    fn leaving_a_brief_area_costs_its_shortfall_whatever_the_share() {
        assert_eq!(leaving_with_share(&[("G", 4.0), ("C", 4.0)], 0.5), -0.875);
    }

    #[test]
    fn a_closing_segment_repays_its_part_of_an_established_area() {
        assert_eq!(closing(&[("G", 4.0), ("C", 4.0)], false), 0.25);
    }

    #[test]
    fn a_closing_segment_repays_only_up_to_an_established_area() {
        assert_eq!(closing(&[("C", 14.0), ("C", 4.0)], false), 0.125);
    }

    #[test]
    fn the_end_of_the_piece_repays_the_rest_of_the_area() {
        assert_eq!(closing(&[("G", 4.0), ("C", 4.0)], true), 1.0);
    }
}
