//! Rules about how chords function in succession.

use super::function_arrival;
use super::sources::{BURSTEIN_STRAUS_2016, CAPLIN_2024, KOSTKA_PAYNE_ALMEN_2023};
use crate::engine::finding::{Bears, Finding, Recorder, Silent};
use crate::engine::key_contexts::KeyTransitionContext;
use crate::engine::key_hooks::KeyHook;
use crate::engine::model::{Category, Function, KeySegment, Reading};
use crate::engine::rule::{Citation, Hook, Param, Principle, Rule, Topic};
use crate::pitch::Tpc;
use crate::theory::chord::Quality;
use crate::theory::key::Key;

pub const RULES: &[Rule] = &[
    Rule {
        id: "function.diatonic_preference",
        location: concat!(file!(), ":", line!()),
        topic: Topic::Function,
        summary: "Prefer diatonic readings. Altered chords (applied chords, mixture, the Neapolitan and \
                  augmented sixths) are read only when the notes call for them. Mixture chords whose only \
                  borrowed tone is the lowered sixth degree, the most common kind, cost half as much. \
                  An applied chord that continues a tonicization costs three quarters as much: one \
                  that follows a chord applied to the same degree, or follows that degree's own chord \
                  right after a chord applied to it, as in V/V–V–V/V. A longer tonicization is heard \
                  as one excursion to the tonicized degree, not as a new choice at every chord.",
        citations: &[
            Citation { source: KOSTKA_PAYNE_ALMEN_2023, locator: "p. 255 (chromaticism and altered chords)" },
            Citation {
                source: KOSTKA_PAYNE_ALMEN_2023,
                locator: "p. 278 (a bracket under a passage labels a longer tonicization)",
            },
            Citation {
                source: KOSTKA_PAYNE_ALMEN_2023,
                locator: "pp. 298–299 (the line between modulation and tonicization is not clearly defined)",
            },
            Citation {
                source: KOSTKA_PAYNE_ALMEN_2023,
                locator: "p. 361 (ii°, iiø7, iv and vii°7 are the most frequent borrowed chords in major)",
            },
        ],
        principles: &[
            Principle {
                about: "category.altered",
                text: "A chord borrowed from another key, such as a secondary dominant, is heard only when its notes call for it.",
                citation: 0,
                pages: "p. 255",
            },
            Principle {
                about: "category.continues_tonicization",
                text: "A run of chords pointing to the same degree is heard as one turn toward it, not as a new choice at each chord.",
                citation: 1,
                pages: "p. 278",
            },
        ],
        default_weight: 1.0,
        params: &[LOWERED_SIXTH_MIXTURE, CONTINUED_TONICIZATION],
        hooks: &[Hook::Key(KeyHook::Transition(diatonic_preference))],
    },
    Rule {
        id: "function.applied_resolution",
        location: concat!(file!(), ":", line!()),
        topic: Topic::Function,
        summary: "An applied chord should be followed by the chord it tonicizes. A chord applied to V \
                  may move first to a tonic six-four, since the cadential I64 delays V and stands for it. \
                  The arrival earns no credit where the bass struck there lies outside the chord and the \
                  notes sounding there spell another complete chord, as in a deceptive resolution.",
        citations: &[
            Citation {
                source: KOSTKA_PAYNE_ALMEN_2023,
                locator: "pp. 256–260, 273–276 (secondary functions in context)",
            },
            Citation {
                source: KOSTKA_PAYNE_ALMEN_2023,
                locator: "pp. 261, 276 (V7/V or viiø7/V moving to I64 is not an irregular resolution, since the I64 delays V)",
            },
            Citation {
                source: KOSTKA_PAYNE_ALMEN_2023,
                locator: "p. 286 (secondary functions also resolve deceptively, most often V7/x to the submediant of x)",
            },
        ],
        principles: &[],
        default_weight: 0.75,
        params: &[UNRESOLVED_COST],
        hooks: &[Hook::Key(KeyHook::Transition(applied_resolution))],
    },
    Rule {
        id: "function.dominant_resolution",
        location: concat!(file!(), ":", line!()),
        topic: Topic::Function,
        summary: "Prefer readings in which a dominant-function chord (V, V7, or the leading-tone triad \
                  or seventh chord) is followed by I (or i) of the same key. A tonic six-four does not \
                  count, since the cadential I64 delays V rather than resolving it. Nor does a tonic whose \
                  arrival sounds another chord: where the bass struck there lies outside the tonic triad \
                  and the notes sounding there spell another complete triad or seventh chord, the \
                  dominant has moved deceptively, as V–vi does, and the expected tonic is not heard.",
        citations: &[
            Citation {
                source: KOSTKA_PAYNE_ALMEN_2023,
                locator: "pp. 95–98 (harmonic progression; the I and V chords)",
            },
            Citation { source: KOSTKA_PAYNE_ALMEN_2023, locator: "p. 102 (vii° substitutes for V)" },
            Citation {
                source: KOSTKA_PAYNE_ALMEN_2023,
                locator: "pp. 240, 242 (viiø7 and vii°7 have a dominant function and resolve to tonic)",
            },
            Citation {
                source: KOSTKA_PAYNE_ALMEN_2023,
                locator: "p. 135 (the cadential I64 does not represent a tonic function)",
            },
            Citation {
                source: KOSTKA_PAYNE_ALMEN_2023,
                locator: "pp. 88, 147, 262 (V–vi is the deceptive progression; a deceptive cadence is heard when the ear expects V–I and hears V–? instead; a dominant followed by anything but a tonic triad moves deceptively)",
            },
            Citation {
                source: BURSTEIN_STRAUS_2016,
                locator: "pp. 274, 280 (V–vi substitutes for V–I, a deceptive cadence; vi6 over the tonic is a tonic with an embellishing tone)",
            },
            Citation {
                source: CAPLIN_2024,
                locator: "p. 151 (the final tonic replaced by another harmony, most often VI over the sixth degree)",
            },
        ],
        principles: &[],
        default_weight: 0.75,
        params: &[],
        hooks: &[Hook::Key(KeyHook::Transition(dominant_resolution))],
    },
];

/// The cost of a mixture chord whose only borrowed tone is the lowered sixth degree,
/// against 1 for other altered chords.
const LOWERED_SIXTH_MIXTURE: Param = Param {
    index: 0,
    name: "lowered_sixth_mixture",
    default: 0.5,
    unit: "ratio",
    provenance: "chosen: b557b0a, round 1 (Kostka, Payne and Almen 2023, p. 361, name these the most frequent borrowed chords but give no rate; only 0.5 tried: full +0.1); measured: sweeps/round7-constants.json, round 7 (0.25 / 0.375 / 0.75 / 1: tune full -0.02 / -0.03 / -0.07 / -0.10; kept)",
};
/// The cost of an applied chord that continues a tonicization, against 1 for one that begins it.
const CONTINUED_TONICIZATION: Param = Param {
    index: 1,
    name: "continued_tonicization",
    default: 0.75,
    unit: "ratio",
    provenance: "measured: de9d21b, round 5 (0 / 0.25 / 0.5 / 0.625 / 0.75 / 0.875: tune full -0.26 / -0.09 / +0.03 / +0.04 / +0.06 / +0.04); measured: sweeps/round7-constants.json, round 7 (0.5 / 0.625 / 0.875 / 1: tune full -0.02 / -0.00 / +0.01 / -0.04; kept)",
};
/// The cost of an applied chord not followed by the chord it tonicizes,
/// against a credit of 1 for one that is.
const UNRESOLVED_COST: Param = Param {
    index: 0,
    name: "unresolved_cost",
    default: 1.0,
    unit: "ratio to the credit",
    provenance: "chosen: 4e0fbe2, round 1 (not swept); measured: sweeps/round7-constants.json, round 7 (0.5 / 0.75 / 1.5 / 2: tune full -0.00 / +0.02 / -0.08 / -0.21; kept)",
};

/// Reports whether the notes where the next chord arrives contradict it, so that a resolution to it is not earned.
fn is_contradicted(context: &KeyTransitionContext) -> bool {
    function_arrival::contradicts(context.slice, context.next.chord)
}

fn diatonic_preference(context: &KeyTransitionContext, params: &[f64]) -> f32 {
    assess_diatonic(context, params, &mut Silent)
}

/// Scores a transition as `diatonic_preference` does, and records the new reading's category
/// and whether it continues a tonicization or borrows only the lowered sixth degree.
pub fn assess_diatonic<R: Recorder>(context: &KeyTransitionContext, params: &[f64], recorder: &mut R) -> f32 {
    let next = context.next;
    let (condition, score) = match next.function.category {
        Category::Diatonic => (("diatonic", Bears::For), 0.0),
        Category::Mixture if borrows_only_lowered_sixth(next) => {
            (("lowered_sixth_only", Bears::Against), -LOWERED_SIXTH_MIXTURE.read(params) as f32)
        }
        Category::Applied if continues_tonicization(context) => {
            (("continues_tonicization", Bears::Against), -CONTINUED_TONICIZATION.read(params) as f32)
        }
        _ => (("altered", Bears::Against), -1.0),
    };
    if R::ON {
        let category = format!("{:?}", next.function.category).to_lowercase();
        let mut finding = Finding::new("category", score)
            .value("category", category)
            .value("chord", crate::pitch::tpc_name(next.chord.root))
            .condition(condition.0, condition.1);
        if let Some(target) = next.function.tonicized {
            finding = finding.value("tonicized", target.name());
        }
        recorder.record(finding);
    }
    score
}

/// Reports whether an applied chord continues a tonicization already under way:
/// the chord just before it, in the same key, is applied to the same degree,
/// or is that degree's own chord following a chord applied to it.
fn continues_tonicization(context: &KeyTransitionContext) -> bool {
    let next = context.next;
    let Some(target) = next.function.tonicized else { return false };
    let mut recent = context.history.segments().take_while(|s| s.function.key == next.function.key);
    let tonicizes = |segment: &KeySegment| segment.function.tonicized == Some(target);
    match recent.next() {
        Some(previous) if tonicizes(&previous) => true,
        Some(previous)
            if previous.heard.chord.root == target.tonic && previous.function.tonicized.is_none() =>
        {
            recent.next().is_some_and(|s| tonicizes(&s))
        }
        _ => false,
    }
}

/// Reports whether the only chord tone foreign to the key is the lowered sixth degree,
/// as in ii°, iiø7, iv and vii°7 borrowed into major.
fn borrows_only_lowered_sixth(reading: &Reading) -> bool {
    let is_altered = |&tpc: &Tpc| reading.function.key.degree_of(tpc).alteration != 0;
    reading.chord.members().filter(is_altered).all(|tpc| reading.function.key.degree_of(tpc).number == 6)
}

fn applied_resolution(context: &KeyTransitionContext, params: &[f64]) -> f32 {
    let Some(previous) = context.previous else {
        return 0.0;
    };
    match previous.function.tonicized {
        Some(target) if target.tonic == context.next.chord.root => {
            if is_contradicted(context) {
                0.0
            } else {
                1.0
            }
        }
        Some(target) if delays_dominant(target, previous.function.key, context) => 1.0,
        Some(_) => -UNRESOLVED_COST.read(params) as f32,
        None => 0.0,
    }
}

/// Reports whether a chord applied to `target` in `key` moves to a tonic six-four that delays it:
/// `target` is the dominant of the key, and the next chord is that key's tonic over its fifth.
fn delays_dominant(target: Key, key: Key, context: &KeyTransitionContext) -> bool {
    let next = context.next;
    let is_tonic = next.function == Function::diatonic(key) && next.chord.root == key.tonic;
    is_tonic && target.tonic == key.tonic + 1 && is_tonic_six_four(context)
}

/// Reports whether the next chord sounds over its fifth on the slice where it opens.
fn is_tonic_six_four(context: &KeyTransitionContext) -> bool {
    context.slice.bass().is_some_and(|n| context.next.chord.member_index(n.tpc) == Some(2))
}

fn dominant_resolution(context: &KeyTransitionContext, _: &[f64]) -> f32 {
    let Some(previous) = context.previous else {
        return 0.0;
    };
    let reading = previous.reading();
    let next = context.next;
    let resolves = next.function.key == reading.function.key && next.chord.root == reading.function.key.tonic;
    let rewarded = reading.function.tonicized.is_none() && has_dominant_function(reading) && resolves;
    if rewarded && !is_contradicted(context) && !is_tonic_six_four(context) { 1.0 } else { 0.0 }
}

/// Reports whether a chord is V, V7, or a leading-tone triad or seventh chord of its key.
fn has_dominant_function(reading: Reading) -> bool {
    let root = reading.chord.root - reading.function.key.tonic;
    match reading.chord.quality {
        Quality::Major | Quality::DominantSeventh => root == 1,
        Quality::Diminished | Quality::DiminishedSeventh | Quality::HalfDiminishedSeventh => root == 5,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::model::Function;
    use crate::engine::test_layers::{history_after, key_segment, path_of};
    use crate::pitch::tpc_from_name;
    use crate::score::slicing::Slice;
    use crate::theory::chord::Chord;
    use crate::theory::key::Key;

    fn reading(key: &str, root: &str, quality: Quality, category: Category) -> Reading {
        let chord = Chord::new(tpc_from_name(root).unwrap(), quality);
        let key = Key::parse(key, "major").unwrap();
        Reading { chord, function: Function { key, tonicized: None, category } }
    }

    /// Returns a segment in C major given as (root, quality, tonicized key).
    fn segment(&(root, quality, target): &(&str, Quality, Option<&str>)) -> KeySegment {
        let mut reading = reading("C", root, quality, Category::Diatonic);
        reading.function.tonicized = target.map(|t| Key::parse(t, "major").unwrap());
        key_segment(reading)
    }

    /// Scores reading D major as V/V in C major after a path of the given chords.
    fn secondary_dominant_after(chords: &[(&str, Quality, Option<&str>)]) -> f32 {
        let path = path_of(&chords.iter().map(segment).collect::<Vec<_>>());
        let mut next = reading("C", "D", Quality::Major, Category::Applied);
        next.function.tonicized = Key::parse("G", "major");
        let slice = Slice {
            start: 0.0,
            duration: 1.0,
            notes: vec![],
            measure: 0,
            metric_level: 0,
            phrase: 0,
            key_signature: None,
            replaces_ending: None,
        };
        let history = history_after(&path, &[]);
        let previous = path.segment(history.last);
        diatonic_preference(
            &KeyTransitionContext { previous: Some(&previous), next: &next, slice: &slice, history },
            &RULES[0].default_params(),
        )
    }

    #[test]
    fn an_applied_chord_beginning_a_tonicization_costs_in_full() {
        assert_eq!(secondary_dominant_after(&[("C", Quality::Major, None)]), -1.0);
    }

    #[test]
    fn an_applied_chord_after_its_target_and_a_chord_applied_to_it_costs_less() {
        let chords = [("D", Quality::DominantSeventh, Some("G")), ("G", Quality::Major, None)];
        assert_eq!(secondary_dominant_after(&chords), -0.75);
    }

    #[test]
    fn an_applied_chord_after_another_applied_to_the_same_degree_costs_less() {
        assert_eq!(secondary_dominant_after(&[("D", Quality::DominantSeventh, Some("G"))]), -0.75);
    }

    #[test]
    fn an_applied_chord_after_its_target_alone_costs_in_full() {
        let chords = [("C", Quality::Major, None), ("G", Quality::Major, None)];
        assert_eq!(secondary_dominant_after(&chords), -1.0);
    }

    /// Scores V7/V in C major moving to C major whose opening slice has the named bass.
    fn applied_to_dominant_then_tonic_over(bass: &str) -> f32 {
        let mut applied = reading("C", "D", Quality::DominantSeventh, Category::Applied);
        applied.function.tonicized = Key::parse("G", "major");
        let next = reading("C", "C", Quality::Major, Category::Diatonic);
        transition_score(applied, next, &struck(&[bass]), 1)
    }

    /// Returns a downbeat slice on which the named notes, lowest first, are struck together.
    fn struck(names: &[&str]) -> Slice {
        let note = |(index, name): (usize, &&str)| crate::score::slicing::SliceNote {
            tpc: tpc_from_name(name).unwrap(),
            midi: 43 + 5 * index as i32,
            attacked: true,
            onset_level: 4,
            part: index as u16,
            melody: false,
        };
        let notes = names.iter().enumerate().map(note).collect();
        Slice {
            start: 0.0,
            duration: 1.0,
            notes,
            measure: 0,
            metric_level: 4,
            phrase: 0,
            key_signature: None,
            replaces_ending: None,
        }
    }

    /// Scores the rule at `index` of `RULES` for moving from one reading to the next over a slice.
    fn transition_score(previous: Reading, next: Reading, slice: &Slice, index: usize) -> f32 {
        let path = path_of(&[key_segment(previous)]);
        let history = history_after(&path, &[]);
        let previous = path.segment(history.last);
        let context = KeyTransitionContext { previous: Some(&previous), next: &next, slice, history };
        (RULES[index].hooks.iter().find_map(|hook| match hook {
            Hook::Key(KeyHook::Transition(score)) => Some(*score),
            _ => None,
        }))
        .unwrap()(&context, &RULES[index].default_params())
    }

    /// Scores `function.dominant_resolution` for V7 moving to I in C major over the named notes.
    fn dominant_seventh_then_tonic_over(names: &[&str]) -> f32 {
        let dominant = reading("C", "G", Quality::DominantSeventh, Category::Diatonic);
        let tonic = reading("C", "C", Quality::Major, Category::Diatonic);
        transition_score(dominant, tonic, &struck(names), 2)
    }

    #[test]
    fn a_dominant_moving_to_the_tonic_triad_resolves() {
        assert_eq!(dominant_seventh_then_tonic_over(&["C", "G", "C", "E"]), 1.0);
    }

    #[test]
    fn a_dominant_moving_to_a_complete_submediant_is_not_paid_as_resolved() {
        assert_eq!(dominant_seventh_then_tonic_over(&["A", "C", "E", "C"]), 0.0);
    }

    #[test]
    fn a_dominant_moving_to_the_tonic_with_a_sixth_over_its_root_resolves() {
        assert_eq!(dominant_seventh_then_tonic_over(&["C", "E", "A", "C"]), 1.0);
    }

    /// Scores `function.applied_resolution` for V7/V in C major moving to V over the named notes.
    fn applied_dominant_then_target_over(names: &[&str]) -> f32 {
        let mut applied = reading("C", "D", Quality::DominantSeventh, Category::Applied);
        applied.function.tonicized = Key::parse("G", "major");
        let target = reading("C", "G", Quality::Major, Category::Diatonic);
        transition_score(applied, target, &struck(names), 1)
    }

    #[test]
    fn an_applied_dominant_moving_to_its_target_resolves() {
        assert_eq!(applied_dominant_then_target_over(&["G", "D", "G", "B"]), 1.0);
    }

    #[test]
    fn an_applied_dominant_moving_to_a_complete_submediant_of_its_target_earns_nothing() {
        assert_eq!(applied_dominant_then_target_over(&["E", "G", "B", "G"]), 0.0);
    }

    #[test]
    fn a_chord_applied_to_v_moving_to_a_cadential_six_four_resolves() {
        assert_eq!(applied_to_dominant_then_tonic_over("G"), 1.0);
    }

    #[test]
    fn a_chord_applied_to_v_moving_to_a_root_position_tonic_is_unresolved() {
        assert_eq!(applied_to_dominant_then_tonic_over("C"), -1.0);
    }

    #[test]
    fn leading_tone_seventh_has_dominant_function() {
        let vii7 = reading("C", "B", Quality::HalfDiminishedSeventh, Category::Diatonic);
        assert!(has_dominant_function(vii7));
    }

    #[test]
    fn subdominant_has_no_dominant_function() {
        let iv = reading("C", "F", Quality::Major, Category::Diatonic);
        assert!(!has_dominant_function(iv));
    }

    #[test]
    fn borrowed_diminished_seventh_borrows_only_the_lowered_sixth() {
        let vii7 = reading("C", "B", Quality::DiminishedSeventh, Category::Mixture);
        assert!(borrows_only_lowered_sixth(&vii7));
    }

    #[test]
    fn borrowed_submediant_also_borrows_the_lowered_third() {
        let flat_vi = reading("C", "Ab", Quality::Major, Category::Mixture);
        assert!(!borrows_only_lowered_sixth(&flat_vi));
    }
}
