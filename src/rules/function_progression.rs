//! Rules about how chords function in succession.

use super::sources::KOSTKA_PAYNE_ALMEN_2023;
use crate::engine::finding::{Bears, Explainer, Finding, Recorder, Silent};
use crate::engine::key_contexts::KeyTransitionContext;
use crate::engine::key_hooks::KeyHook;
use crate::engine::model::{Category, KeySegment, Reading};
use crate::engine::rule::{Citation, Hook, Param, Principle, Rule, Topic};
use crate::pitch::Tpc;
use crate::theory::diatonic::is_diatonic;

pub const RULES: &[Rule] = &[Rule {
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
    explainers: &[Explainer::KeyTransition(assess_diatonic)],
    default_weight: 1.0,
    params: &[LOWERED_SIXTH_MIXTURE, CONTINUED_TONICIZATION],
    hooks: &[Hook::Key(KeyHook::Transition(diatonic_preference))],
}];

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
fn diatonic_preference(context: &KeyTransitionContext, params: &[f64]) -> f32 {
    assess_diatonic(context, params, &mut Silent)
}

/// Scores a transition as `diatonic_preference` does, and records the new reading's category,
/// whether it continues a tonicization or borrows only the lowered sixth degree,
/// and whether an applied chord's notes all lie in the key.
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
            .condition(condition.0, condition.1)
            .condition_if(is_applied_within_key(next), "notes_in_key", Bears::Neither);
        if let Some(target) = next.function.tonicized {
            finding = finding.value("tonicized", target.name());
        }
        recorder.record(finding);
    }
    score
}

/// Reports whether an applied chord has all its notes in the key, as V7/III does in minor.
fn is_applied_within_key(reading: &Reading) -> bool {
    reading.function.category == Category::Applied && is_diatonic(reading.chord, reading.function.key)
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::model::Function;
    use crate::engine::test_layers::{history_after, key_segment, path_of};
    use crate::pitch::tpc_from_name;
    use crate::score::slicing::Slice;
    use crate::theory::chord::{Chord, Quality};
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

    /// A dominant seventh read in a minor key as applied to the given target.
    fn applied_in_minor(key: &str, root: &str, target: (&str, &str)) -> Reading {
        let chord = Chord::new(tpc_from_name(root).unwrap(), Quality::DominantSeventh);
        let (key, tonicized) = (Key::parse(key, "minor").unwrap(), Key::parse(target.0, target.1));
        Reading { chord, function: Function { key, tonicized, category: Category::Applied } }
    }

    #[test]
    fn the_dominant_of_the_mediant_in_minor_has_its_notes_in_the_key() {
        assert!(is_applied_within_key(&applied_in_minor("C", "Bb", ("Eb", "major"))));
    }

    #[test]
    fn the_dominant_of_the_dominant_in_minor_has_a_note_outside_the_key() {
        assert!(!is_applied_within_key(&applied_in_minor("C", "D", ("G", "major"))));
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
