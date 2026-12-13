//! How well the notes of a slice fit the chord of a reading: the members that account for them.

use super::pedal::{PEDAL, PEDAL_DISCOUNT, PEDAL_FROM_CHORD_TONE, PEDAL_ROOT_TEST};
use crate::engine::chord::hooks::{ChordHook, ChordSliceContext};
use crate::engine::finding::{Bears, Explainer, Finding, Recorder, Silent};
use crate::engine::rule::{Citation, Hook, Param, Principle, Rule, Topic};
use crate::rules::chord::ornament_figure::{OrnamentFigure, ornament_figure};
use crate::rules::chord::pedal::PedalTest;
use crate::rules::sources::{CAPLIN_2024, KOSTKA_PAYNE_ALMEN_2023, TEMPERLEY_2001};
use crate::score::slicing::{Slice, SliceNote};

pub const RULE: Rule = Rule {
    id: "chord.compatibility",
    location: concat!(file!(), ":", line!()),
    topic: Topic::Chord,
    summary: "Prefer chords whose members account for the sounding notes, valuing chord members in \
              the order root, fifth, third, seventh. Each slice scores the mean value of its chord \
              tones, times its duration. A note that makes a passing or neighboring figure off the \
              beat, or a suspension, tied or struck again, judged from its own line and the metre \
              before any chord is named, counts for less in that mean whatever the chord, so no \
              chord gains by taking it in as a chord tone. Where only one pitch class sounds, as in a \
              single line or a unison, the slice counts for less, since a line's pitches do not by \
              themselves name its chords: the harmony already heard continues under it unless context \
              decides otherwise.",
    citations: &[
        Citation { source: TEMPERLEY_2001, locator: "pp. 149–154 (HPR 1, Compatibility Rule)" },
        Citation {
            source: TEMPERLEY_2001,
            locator: "pp. 153–154 (HPR 4: ornamental tones are preferably metrically weak and followed by a step)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 186 (nonchord tones classed by how they are approached and left); p. 187 (a passing \
                      tone fills the space between two tones by step); p. 195 (a neighboring tone \
                      embellishes the tone heard before and after it); pp. 195–196 (a suspension is \
                      held from its preparation, tied to it or not, falls on an accented beat and \
                      resolves a second below; the bass only sometimes moves as it resolves)",
        },
        Citation {
            source: TEMPERLEY_2001,
            locator: "p. 160 (the pitches of a melody do not uniquely identify its chords; context decides)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 213 (nonchord tones in a melody alone can be named only arbitrarily)",
        },
        Citation {
            source: CAPLIN_2024,
            locator: "p. 468 (where the texture thins to a single line, the harmony before it continues to be prolonged)",
        },
    ],
    principles: &[
        Principle {
            about: "slice_notes",
            text: "The chord heard is the one whose notes account for most of what sounds, the root and fifth above all.",
            citation: 0,
            pages: "pp. 149–154",
        },
        Principle {
            about: "slice_notes.single_line",
            text: "A single line does not by itself name its chords: the harmony already heard goes on under it.",
            citation: 5,
            pages: "p. 468",
        },
    ],
    explainers: &[Explainer::ChordSlice(assess_compatibility)],
    default_weight: 1.0,
    params: &[
        THIRD_VALUE,
        FIFTH_VALUE,
        SEVENTH_VALUE,
        ENHARMONIC_SHARE,
        PASSING_DISCOUNT,
        SUSPENSION_DISCOUNT,
        RESTRUCK_DISCOUNT,
        LINE_WEIGHT,
        PEDAL_DISCOUNT,
        PEDAL_FROM_CHORD_TONE,
        PEDAL_ROOT_TEST,
    ],
    hooks: &[Hook::Chord(ChordHook::Slice(compatibility))],
};

/// The values of the third, fifth and seventh of the chord, against 1 for the root.
/// HPR 1 orders them root, fifth, third, seventh.
const THIRD_VALUE: Param = Param {
    index: 0,
    name: "third_value",
    default: 0.8,
    unit: "ratio to the root",
    provenance: "chosen: 4e0fbe2, round 1 (Temperley 2001, p. 149, gives the order root, fifth, third, seventh but no values); measured: sweeps/round7-constants.json, round 7 (0.6 / 0.7 / 0.85: tune full -0.37 / -0.17 / -0.00; kept)",
};
const FIFTH_VALUE: Param = Param {
    index: 1,
    name: "fifth_value",
    default: 0.9,
    unit: "ratio to the root",
    provenance: "chosen: 4e0fbe2, round 1 (Temperley 2001, p. 149, gives the order root, fifth, third, seventh but no values); measured: sweeps/round7-constants.json, round 7 (0.85 / 0.95 / 1: tune full -0.02 / -0.01 / -0.08; kept)",
};
const SEVENTH_VALUE: Param = Param {
    index: 2,
    name: "seventh_value",
    default: 0.5,
    unit: "ratio to the root",
    provenance: "chosen: 4e0fbe2, round 1 (Temperley 2001, p. 149, gives the order root, fifth, third, seventh but no values); measured: sweeps/round7-constants.json, round 7 (0.25 / 0.375 / 0.625 / 0.75: tune full -0.09 / -0.06 / -0.09 / -0.20; kept)",
};
/// The share of a chord tone's value earned by a note that matches it only enharmonically,
/// since the spelling disagrees.
const ENHARMONIC_SHARE: Param = Param {
    index: 3,
    name: "enharmonic_share",
    default: 0.5,
    unit: "ratio",
    provenance: "chosen: 4e0fbe2, round 1 (Temperley 2001, p. 149, scores spelled pitches); measured: sweeps/round7-constants.json, round 7 (0 / 0.25 / 0.75 / 1: tune full +0.01 / +0.02 / -0.02 / -0.03; kept)",
};

fn compatibility(context: &ChordSliceContext, params: &[f64]) -> f32 {
    assess_compatibility(context, params, &mut Silent)
}

/// The names of chord members by index, in the order root, third, fifth, seventh.
const MEMBER_NAMES: [&str; 4] = ["root", "third", "fifth", "seventh"];

/// Scores a slice as `compatibility` does, and records each note as the chord member it counts as,
/// or as a nonchord tone, with the ornamental figure that lowers its weight.
pub fn assess_compatibility<R: Recorder>(
    context: &ChordSliceContext,
    params: &[f64],
    recorder: &mut R,
) -> f32 {
    let notes = &context.slice.notes;
    if notes.is_empty() {
        return 0.0;
    }
    let chord = context.chord;
    let (third, fifth, seventh) =
        (THIRD_VALUE.read(params), FIFTH_VALUE.read(params), SEVENTH_VALUE.read(params));
    let member_values = [1.0, third as f32, fifth as f32, seventh as f32];
    let enharmonic_share = ENHARMONIC_SHARE.read(params) as f32;
    let value =
        |note: &SliceNote| match (chord.member_index(note.tpc), chord.member_index_enharmonic(note.tpc)) {
            (Some(member), _) => member_values[member],
            (None, Some(member)) => member_values[member] * enharmonic_share,
            (None, None) => 0.0,
        };
    let discounts =
        (PASSING_DISCOUNT.read(params), SUSPENSION_DISCOUNT.read(params), RESTRUCK_DISCOUNT.read(params));
    let pedal = PedalTest::read(PEDAL, params);
    let weight = |n: &SliceNote| structural_weight(context, n, discounts) * pedal.weight(context, n);
    let weights: Vec<f32> = notes.iter().map(weight).collect();
    let total: f32 = weights.iter().sum();
    let duration = context.slice.duration as f32 * line_weight(context.slice, params);
    let score = if total <= 0.0 {
        notes.iter().map(value).sum::<f32>() / notes.len() as f32 * duration
    } else {
        notes.iter().zip(&weights).map(|(n, w)| value(n) * w).sum::<f32>() / total * duration
    };
    if R::ON {
        let mut finding = Finding::new("slice_notes", score).at(context.index).condition_if(
            context.slice.is_single_line(),
            "single_line",
            Bears::Neither,
        );
        for (index, note) in notes.iter().enumerate() {
            let member = chord.member_index_enharmonic(note.tpc);
            let role = member.map_or("nonchord", |m| MEMBER_NAMES[m]);
            finding = finding.note(context.index, index, role);
            let figure = ornament_figure(context.slices, context.index, note);
            finding = finding.condition_if(
                member.is_some() && figure.is_some(),
                "chord_tone_in_figure",
                Bears::Neither,
            );
        }
        recorder.record(finding);
    }
    score
}

/// The share of a slice's evidence counted when only one pitch class sounds, as in a single line or a unison.
const LINE_WEIGHT: Param = Param {
    index: 7,
    name: "line_weight",
    default: 0.5,
    unit: "ratio",
    provenance: "measured: r25-line-evidence, round 25 (Temperley 2001, p. 160, and Kostka, Payne and Almén 2023, p. 213, say a line alone does not name its chords but give no value; 0.75 / 0.5 / 0.25: tune chord +0.01 / +0.11 / +0.15, full +0.01 / +0.03 / +0.09 against round25 at 62aeeb9; 0.5 kept: its chord interval, +0.02 to +0.22, excludes zero, and at 0.25 variations_and_grounds loses 1.95 full)",
};

/// Returns the share of a slice's evidence that counts: `LINE_WEIGHT` where one pitch class sounds, and 1 otherwise.
fn line_weight(slice: &Slice, params: &[f64]) -> f32 {
    if slice.is_single_line() { LINE_WEIGHT.read(params) as f32 } else { 1.0 }
}

/// Returns how much a note counts as evidence for any chord: 1 less the discount of the ornamental figure
/// it makes in its own melodic context, or 1 if it makes none.
fn structural_weight(
    context: &ChordSliceContext,
    note: &SliceNote,
    (passing, suspension, restruck): (f64, f64, f64),
) -> f32 {
    if passing == 0.0 && suspension == 0.0 && restruck == 0.0 {
        return 1.0;
    }
    match ornament_figure(context.slices, context.index, note) {
        Some(OrnamentFigure::Passing) => 1.0 - passing as f32,
        Some(OrnamentFigure::Suspension) => 1.0 - suspension as f32,
        Some(OrnamentFigure::RestruckSuspension) => 1.0 - restruck as f32,
        None => 1.0,
    }
}

/// The share of a note's evidence removed when it is judged a passing or neighbor tone
/// from its own melodic context, before any chord is named.
const PASSING_DISCOUNT: Param = Param {
    index: 4,
    name: "passing_discount",
    default: 0.3,
    unit: "ratio",
    provenance: "measured: r20-structural, round 20 (at suspension_discount 1, 0.3 / 0.4 / 0.5 / 0.6: tune full +0.06 / +0.05 / +0.05 / +0.06, chord +0.09 / +0.08 / +0.09 / +0.08, hard-class root +0.30 / +0.32 / +0.34 / +0.35 against runs/round20/base.json; 0.3 kept for its full interval, +0.01 to +0.12)",
};
/// The share of a note's evidence removed when it is judged a suspension from its own context.
const SUSPENSION_DISCOUNT: Param = Param {
    index: 5,
    name: "suspension_discount",
    default: 1.0,
    unit: "ratio",
    provenance: "measured: r20-structural, round 20 (at passing_discount 0.4, 0.75 / 1: tune full +0.05 / +0.05, chord +0.08 / +0.08, hard-class root +0.28 / +0.32; alone, 0.5 / 1: hard-class root +0.01 / +0.12, against runs/round20/base.json; 1 kept)",
};
/// The share of a note's evidence removed when it is judged a suspension struck again rather than tied.
/// A chord tone repeated into the next chord can make the same figure, so it may count for more than a tied one.
const RESTRUCK_DISCOUNT: Param = Param {
    index: 6,
    name: "restruck_discount",
    default: 0.75,
    unit: "ratio",
    provenance: "measured: r20-structural2, round 20 (0.5 / 0.6 / 0.75 / 0.9 / 1: tune full +0.02 / +0.03 / +0.03 / +0.03 / +0.03, chord +0.02 / +0.02 / +0.03 / +0.02 / +0.02, hard-class root +0.04 / +0.05 / +0.07 / +0.08 / +0.12 against r20-structural; 0.75 kept: its chord and full eq intervals, +0.01 to +0.04 and +0.01 to +0.06, exclude zero, and its hard-class root gain exceeds that of 0.5 or 0.6; at 0.9 and 1 the chord interval reaches zero)",
};

#[cfg(test)]
mod tests {
    use super::*;

    fn note(midi: i32, attacked: bool, onset_level: u8) -> SliceNote {
        SliceNote { tpc: 0, midi, attacked, part: 0, voice: 1, melody: false, onset_level }
    }

    fn slice(notes: Vec<SliceNote>, metric_level: u8) -> Slice {
        Slice {
            start: 0.0,
            duration: 1.0,
            notes,
            measure: 0,
            metric_level,
            phrase: 0,
            key_signature: None,
            replaces_ending: None,
        }
    }

    #[test]
    fn a_single_line_counts_for_the_line_weight() {
        let line = slice(vec![note(61, true, 0), note(73, true, 0)], 0);
        assert_eq!(line_weight(&line, &RULE.default_params()), 0.5);
    }

    #[test]
    fn a_slice_of_two_pitch_classes_counts_in_full() {
        let interval = slice(vec![note(60, true, 0), SliceNote { tpc: 4, ..note(64, true, 0) }], 0);
        assert_eq!(line_weight(&interval, &RULE.default_params()), 1.0);
    }
}
