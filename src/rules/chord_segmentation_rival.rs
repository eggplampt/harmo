//! The rule that keeps a chord heard as changing lately and a chord heard as held as rival readings,
//! a round 14 probe that is off by default.

use super::sources::{KOSTKA_PAYNE_ALMEN_2023, TEMPERLEY_2001};
use crate::engine::chord_hooks::{ChordHook, ChordRivalContext, Rival};
use crate::engine::rule::{Citation, Hook, Param, Rule, Topic};

pub const RULES: &[Rule] = &[Rule {
    id: "chord.segmentation_rival",
    topic: Topic::Chord,
    summary: "Keep a chord heard as changing lately and a chord heard as held as rival readings of the \
              latest music, since a brief chord may be a harmony of its own or only an embellishment \
              within a longer one. When the next chord opens, it opens after the best hypothesis whose \
              chord began within the horizon and after the best one whose chord began before it, the \
              second a little less likely. Off by default: in round 14 it raised the chords offered by \
              layer but lowered full on tune (see the commit adding it).",
    citations: &[
        Citation {
            source: TEMPERLEY_2001,
            locator: "pp. 219–221 (the most common harmonic ambiguity is whether something is a chord or \
                      an ornamental event, as with passing chords; the compatibility rule favours the chord, \
                      the strong beat rule the ornament, and we may hear it both ways at once, as surface \
                      harmonies elaborating more prolonged ones)",
        },
        Citation {
            source: TEMPERLEY_2001,
            locator: "pp. 206–207 (a listener keeps several analyses at once and abandons only \
                      implausible ones)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 99 (a chord's domain is expanded by subsidiary chords, a prolongation)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "pp. 119, 137 (passing chords and passing six-fours have a weak harmonic function; \
                      some theorists give them no Roman numeral)",
        },
    ],
    default_weight: 0.0,
    params: &[HORIZON, COST],
    hooks: &[Hook::Chord(ChordHook::Rival(segmentation_rival))],
}];

/// How long a chord counts as having begun lately.
const HORIZON: Param = Param {
    index: 0,
    name: "horizon",
    default: 2.0,
    unit: "quarter notes",
    provenance: "chosen: the offer lag, the time after a moment at which readings are offered for it \
                 (round 14: 1 quarter with a cost of 0.5 gave tune full -0.06, full eq -0.08 [-0.15,-0.01])",
};
/// How far below its lead-in a new segment scores when it opens after the rival rather than the best.
const COST: Param = Param {
    index: 1,
    name: "cost",
    default: 0.5,
    unit: "score",
    provenance: "measured: round 14 (0 / 0.25 / 0.5 / 1: tune full -0.18 / -0.09 / -0.09 / -0.10, \
                 agreement-tune chords offered by layer +3.6 / +3.2 / +2.6 / +1.8 before equalizing \
                 the number offered)",
};

/// The rule's one group, in which every segment is either recent or held.
const GROUP: u64 = 0x5e9;

/// Places a segment as recent, when it has lasted less than the horizon, or as held.
fn segmentation_rival(context: &ChordRivalContext, params: &[f64]) -> Option<Rival> {
    let is_recent = context.segment.duration < HORIZON.read(params);
    Some(Rival { group: GROUP, member: is_recent as u64, cost: COST.read(params) as f32 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::model::ChordSegment;
    use crate::engine::test_layers::chord_segment;
    use crate::pitch::tpc_from_name;
    use crate::theory::chord::{Chord, Quality};

    /// Places a C major segment that has lasted the given number of quarter notes.
    fn place(duration: f64) -> Rival {
        let chord = Chord::new(tpc_from_name("C").unwrap(), Quality::Major);
        let segment = ChordSegment { duration, ..chord_segment(chord) };
        let context = ChordRivalContext { segment: &segment, slices: &[], previous_slice: None };
        segmentation_rival(&context, &RULES[0].default_params()).unwrap()
    }

    #[test]
    fn a_brief_chord_and_a_held_chord_are_rivals() {
        assert!(place(0.5).is_rival_of(place(4.0)));
    }

    #[test]
    fn two_brief_chords_are_not_rivals() {
        assert!(!place(0.5).is_rival_of(place(1.0)));
    }
}
