//! The yes-or-no features the area evidence probe tabulates, and rules that combine two of them.

use super::area_evidence::Passage;
use super::area_passages::Leaving;

/// What a feature is measured over, which says whether a listener could know it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
    /// Within the main analyst's passage, whose end the analyst's labels set:
    /// a listener knows the feature as it sounds, but not where the passage ends.
    Passage,
    /// Over the chords heard from the passage's start, wherever the analyst's passage ends.
    Heard,
    /// Known only once the passage is over and the music has moved on.
    After,
}

/// A feature that holds or not in a passage, with when a listener knows it.
pub struct Check {
    pub name: &'static str,
    pub known: &'static str,
    pub scope: Scope,
    pub holds: fn(&Passage) -> bool,
}

const fn within(name: &'static str, known: &'static str, holds: fn(&Passage) -> bool) -> Check {
    Check { name, known, scope: Scope::Passage, holds }
}

const fn heard(name: &'static str, known: &'static str, holds: fn(&Passage) -> bool) -> Check {
    Check { name, known, scope: Scope::Heard, holds }
}

pub const CHECKS: [Check; 30] = [
    within("lasts 8+ quarters", "after 8 quarters", |p| p.features.quarters >= 8.0),
    within("lasts 16+ quarters", "after 16 quarters", |p| p.features.quarters >= 16.0),
    within("4+ chord changes", "at the 4th change", |p| p.features.chord_changes >= 4),
    within("3+ distinct chords in new key", "at the 3rd chord", |p| p.features.distinct_in_new >= 3),
    within("dominant of new key", "at the dominant", |p| p.features.dominant),
    within("predominant before its dominant", "at the dominant", |p| p.features.predominant_before_dominant),
    within("V-I in new key, I on strong beat", "at the I", |p| p.features.authentic_cadence.is_some()),
    within("that cadence within 4 quarters", "at the I", |p| {
        p.features.authentic_cadence.is_some_and(|c| c <= 4.0)
    }),
    within("cadential six-four in new key", "at the V after it", |p| p.features.cadential_six_four),
    within("fermata on new tonic", "at the fermata", |p| p.features.fermata_on_tonic),
    within("fermata on new dominant", "at the fermata", |p| p.features.fermata_on_dominant),
    within("old tonic never sounds", "running", |p| p.features.old_tonic_share == 0.0),
    within("old tonic on < 25% of frames", "running", |p| p.features.old_tonic_share < 0.25),
    within("new key's own tone sounds", "at the tone", |p| p.features.new_tone_share > 0.0),
    within("new key's own tone on 25%+", "running", |p| p.features.new_tone_share >= 0.25),
    within("old key's own tone cancelled", "running, after new tone", |p| {
        p.features.old_tone_after_new.is_some_and(|s| s < 0.1)
    }),
    within("new tonic chord reached", "at the tonic", |p| p.features.tonic_arrivals >= 1),
    within("new tonic reached 2+ times", "at the 2nd arrival", |p| p.features.tonic_arrivals >= 2),
    within("new tonic chord on 25%+", "running", |p| p.features.tonic_share >= 0.25),
    within("new tonic chord on 50%+", "running", |p| p.features.tonic_share >= 0.5),
    heard("in-key stretch lasts 8+ quarters", "after 8 quarters", |p| p.features.stretch.quarters >= 8.0),
    heard("in-key stretch: 4+ chord changes", "at the 4th change", |p| p.features.stretch.chord_changes >= 4),
    heard("in-key stretch: 3+ distinct chords", "at the 3rd chord", |p| p.features.stretch.distinct >= 3),
    heard("in-key stretch: tonic 2+ times", "at the 2nd arrival", |p| p.features.stretch.tonic_arrivals >= 2),
    heard("in-key stretch: V-I, I strong", "at the I", |p| p.features.stretch.authentic_cadence),
    heard("stretch to old tonic: 8+ quarters", "after 8 quarters", |p| {
        p.features.stretch_without_old_tonic.quarters >= 8.0
    }),
    heard("stretch to old tonic: 4+ changes", "at the 4th change", |p| {
        p.features.stretch_without_old_tonic.chord_changes >= 4
    }),
    heard("stretch to old tonic: tonic 2+", "at the 2nd arrival", |p| {
        p.features.stretch_without_old_tonic.tonic_arrivals >= 2
    }),
    heard("stretch to old tonic: V-I", "at the I", |p| {
        p.features.stretch_without_old_tonic.authentic_cadence
    }),
    Check {
        name: "moves on to a third key",
        known: "after the passage",
        scope: Scope::After,
        holds: |p| p.leaving == Leaving::Third,
    },
];

const FORMS: [&str; 4] = ["{a} and {b}", "{a} or {b}", "{a} and not {b}", "{b} and not {a}"];

/// Whether the rule `form` (an index into `FORMS`) over checks `a` and `b` holds in the passage.
pub fn holds_rule(passage: &Passage, (a, b): (usize, usize), form: usize) -> bool {
    let (x, y) = ((CHECKS[a].holds)(passage), (CHECKS[b].holds)(passage));
    match form {
        0 => x && y,
        1 => x || y,
        2 => x && !y,
        _ => y && !x,
    }
}

pub fn rule_name((a, b): (usize, usize), form: usize) -> String {
    FORMS[form].replace("{a}", CHECKS[a].name).replace("{b}", CHECKS[b].name)
}
