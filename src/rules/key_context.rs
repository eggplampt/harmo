//! Scores how well the music heard up to a slice fits the key of a reading.

use super::key_modal_minor::is_modal_minor;
use super::key_profile::{natural_minor_logs, profile_logs};
use super::sources::{
    BURSTEIN_STRAUS_2016, KOSTKA_PAYNE_ALMEN_2023, SCHULTZ_ET_AL_2018, TEMPERLEY_2001, TEMPERLEY_2007,
};
use crate::engine::finding::{Bears, Finding, Recorder, Silent};
use crate::engine::key_contexts::{KeyCloseContext, KeySliceContext};
use crate::engine::key_hooks::KeyHook;
use crate::engine::rule::{Citation, Hook, Param, Principle, Rule, Topic};
use crate::pitch::pitch_class;
use crate::theory::key::Mode;

pub const RULES: &[Rule] = &[Rule {
    id: "key.context_profile",
    location: concat!(file!(), ":", line!()),
    topic: Topic::Key,
    summary: "Prefer keys that fit the music heard so far, not only the slice itself. Each slice \
              scores the key profile against the pitch memory (memory.pitch): the pitch classes \
              sounding in the slice and in its phrase before it, earlier music counting for less. \
              The fit is multiplied by the slice's duration. A chord that briefly sounds like a \
              tonic is then heard within what led up to it, and the music after a slice counts once \
              it is heard, in the fit of the slices that follow. A minor key is scored with a \
              natural minor profile, in which the subtonic and the raised leading tone exchange \
              values, once the key has been established, by its raised leading tone earlier in the \
              piece or by a piece that opens on its tonic triad over the tonic, and its raised \
              leading tone has not sounded in the last 64 quarter notes. A stretch in natural minor \
              is then not heard as the relative major. With `explained_share` above zero, once a \
              segment closes, the notes outside the key's scale that the interpretation heard earlier \
              in the phrase as members of another chord in the reading's key (memory.explained_notes), \
              such as the B♭ of V⁴₂/IV in C, count that much less in the fit of each of its slices: \
              they have been explained within the key and are not evidence against it.",
    citations: &[
        Citation {
            source: TEMPERLEY_2001,
            locator: "pp. 187–188 (a segment heard in context; key has inertia; KPR 1)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 299 (time spent in the new key and consistent accidentals as evidence of modulation)",
        },
        Citation {
            source: SCHULTZ_ET_AL_2018,
            locator: "p. 69 (a phrase of a Bach chorale ends where the voices reach a fermata)",
        },
        Citation {
            source: BURSTEIN_STRAUS_2016,
            locator: "p. 300 (the raised seventh degree establishes a minor key; the subtonic can undermine it)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 65 (in minor, scale degrees 6 and 7 are variable)",
        },
        Citation {
            source: TEMPERLEY_2007,
            locator: "p. 91 (the folk-song key profiles reflect the natural minor scale)",
        },
        Citation {
            source: TEMPERLEY_2007,
            locator: "p. 121 (the lowered seventh degree is routinely used in minor, quasi-scalar)",
        },
        Citation {
            source: BURSTEIN_STRAUS_2016,
            locator: "p. 368 (pieces usually begin and end in the same key, the main key)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 256 (a tonicization by a secondary function: a change of tonic has not taken place)",
        },
    ],
    principles: &[Principle {
        about: "music_so_far",
        text: "A key, once heard, tends to persist: each passage is heard in the light of the music before it.",
        citation: 0,
        pages: "pp. 187–188",
    }],
    default_weight: 0.5,
    params: &[MODAL_LOOK_BACK, EXPLAINED_SHARE, EXPLAINED_RETURN, EXPLAINED_FOR_OTHER],
    hooks: &[Hook::Key(KeyHook::Slice(context_fit)), Hook::Key(KeyHook::Close(explained_fit))],
}];

/// How far back a minor key's raised leading tone must be absent for the natural minor profile to apply.
const MODAL_LOOK_BACK: Param = Param {
    index: 0,
    name: "modal_look_back",
    default: 64.0,
    unit: "quarter notes",
    provenance: "measured: 6083e2a, round 5 (32 / 48 / 64 / 96: tune full +0.03 / +0.04 / +0.03 / +0.03, both offered 21.02 / 21.07 / 21.10 / 21.09); measured: sweeps/round7-constants.json and round7-constants-refine.json, round 7 (8 / 16 / 24 / 32 / 48 / 96 / 128: tune full +0.07 / +0.07 / +0.05 / +0.03 / +0.01 / +0.01 / -0.00; 16 gives +0.07 [-0.03, +0.20] and tune both offered -0.15 [-0.29, -0.05]; kept)",
};

/// How much less a note counts against a key once the interpretation has explained it as a chromatic
/// member of a chord in that key; 0 leaves the fit as the pitch memory alone gives it.
const EXPLAINED_SHARE: Param = Param {
    index: 1,
    name: "explained_share",
    default: 0.0,
    unit: "ratio",
    provenance: "trial: listener-memory conditional uses (off until it passes the checks)",
};

/// Whether an explained note counts less only once the key's own scale tone on its letter has sounded
/// since it did (1), as the B after the B♭ of V⁴₂/IV in C bears out that C was not left, or always (0).
const EXPLAINED_RETURN: Param = Param {
    index: 2,
    name: "explained_return",
    default: 1.0,
    unit: "switch",
    provenance: "trial: listener-memory conditional uses",
};

/// Whether explained notes count less for keys other than the one they were explained in (1),
/// so that they are not evidence a second time for another key, or against that key itself (0).
const EXPLAINED_FOR_OTHER: Param = Param {
    index: 3,
    name: "explained_for_other",
    default: 1.0,
    unit: "switch",
    provenance: "trial: listener-memory conditional uses",
};

fn context_fit(context: &KeySliceContext, params: &[f64]) -> f32 {
    assess_context_fit(context, params, &mut Silent)
}

/// Scores, once a segment closes, how much better each of its slices fits the reading's key when the
/// notes the interpretation explained earlier as chromatic members of a chord in that key count less.
fn explained_fit(context: &KeyCloseContext, params: &[f64]) -> f32 {
    let share = EXPLAINED_SHARE.read(params) as f32;
    let Some(explained) = context.history.remembered_before().explained.filter(|_| share > 0.0) else {
        return 0.0;
    };
    let reading = context.segment.reading();
    let for_other_keys = EXPLAINED_FOR_OTHER.read(params) != 0.0;
    if (reading.function.key == explained.key) == for_other_keys {
        return 0.0;
    }
    let (slices, first) = (context.history.slices, context.segment.heard.start as usize);
    let change_at = |index: usize| {
        let pitch = context.history.pitch_at(index);
        let borne_out = EXPLAINED_RETURN.read(params) != 0.0;
        let Some(taken) = explained.at_slice(explained.key, &slices[index], pitch, borne_out) else {
            return 0.0;
        };
        let mut without = *pitch;
        for (weight, taken) in without.weights.iter_mut().zip(taken) {
            *weight = (*weight - share * taken).max(0.0);
        }
        let (slice, next_slice, is_opening) = (&slices[index], slices.get(index + 1), index == first);
        let with = KeySliceContext { slice, next_slice, slices, index, reading: &reading, is_opening, pitch };
        let less = KeySliceContext { pitch: &without, ..with };
        assess_context_fit(&less, params, &mut Silent) - assess_context_fit(&with, params, &mut Silent)
    };
    (first..first + context.slices.len()).map(change_at).sum()
}

/// Key names by tonic pitch class, as the finding names the key the music heard so far fits best.
const KEY_NAMES: [&str; 12] = ["C", "Db", "D", "Eb", "E", "F", "F#", "G", "Ab", "A", "Bb", "B"];

/// Scores a slice as `context_fit` does, and records the key that the music heard so far fits best
/// and whether the reading's key is scored as natural minor.
pub fn assess_context_fit<R: Recorder>(context: &KeySliceContext, params: &[f64], recorder: &mut R) -> f32 {
    let weights = context.pitch.weights;
    let total: f32 = weights.iter().sum();
    if total == 0.0 {
        return 0.0;
    }
    let key = context.reading.function.key;
    let tonic = pitch_class(key.tonic) as usize;
    let look_back = MODAL_LOOK_BACK.read(params);
    let is_modal = key.mode == Mode::Minor && is_modal_minor(context.pitch, context.slice, tonic, look_back);
    let logs = if is_modal { natural_minor_logs() } else { profile_logs(key.mode) };
    let fit: f32 = (0..12).map(|pc| weights[pc] * logs[(pc + 12 - tonic) % 12]).sum();
    let score = fit / total * context.slice.duration as f32;
    if R::ON {
        let fit_in = |tonic: usize, mode: Mode| -> f32 {
            let logs = profile_logs(mode);
            (0..12).map(|pc| weights[pc] * logs[(pc + 12 - tonic) % 12]).sum()
        };
        let keys = [Mode::Major, Mode::Minor].into_iter().flat_map(|mode| (0..12).map(move |t| (t, mode)));
        let best = keys.max_by(|a, b| fit_in(a.0, a.1).total_cmp(&fit_in(b.0, b.1)));
        let name = best.map_or(String::new(), |(t, mode)| match mode {
            Mode::Major => KEY_NAMES[t].to_string(),
            Mode::Minor => KEY_NAMES[t].to_lowercase(),
        });
        let finding = Finding::new("music_so_far", score)
            .at(context.index)
            .value("best_key", name)
            .condition_if(is_modal, "natural_minor", Bears::Neither);
        recorder.record(finding);
    }
    score
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::model::{Function, Reading};
    use crate::memory::MemoryParams;
    use crate::memory::pitch::{PITCH, PitchMemory};
    use crate::pitch::tpc_from_name;
    use crate::score::slicing::Slice;
    use crate::score::slicing::SliceNote;
    use crate::theory::chord::{Chord, Quality};
    use crate::theory::key::Key;

    fn slice(start: f64, names: &[&str]) -> Slice {
        let notes = names
            .iter()
            .enumerate()
            .map(|(i, name)| SliceNote {
                tpc: tpc_from_name(name).unwrap(),
                midi: 60 + i as i32,
                attacked: true,
                onset_level: 0,
                part: 0,
                melody: false,
            })
            .collect();
        Slice {
            start,
            duration: 4.0,
            notes,
            measure: start as usize / 4,
            metric_level: 0,
            phrase: 0,
            key_signature: None,
            replaces_ending: None,
        }
    }

    /// A C major passage, I–IV–V–I–IV–V–I, with an F major chord in the middle.
    fn passage() -> Vec<Slice> {
        let chords: [&[&str]; 7] = [
            &["C", "E", "G"],
            &["F", "A", "C"],
            &["G", "B", "D"],
            &["C", "E", "G"],
            &["F", "A", "C"],
            &["G", "B", "D"],
            &["C", "E", "G"],
        ];
        chords.iter().enumerate().map(|(i, names)| slice(4.0 * i as f64, names)).collect()
    }

    fn fit(slices: &[Slice], index: usize, tonic: &str) -> f32 {
        fit_in(slices, index, Key::new(tpc_from_name(tonic).unwrap(), Mode::Major))
    }

    fn fit_in(slices: &[Slice], index: usize, key: Key) -> f32 {
        let chord = Chord::new(tpc_from_name("F").unwrap(), Quality::Major);
        let reading = Reading { chord, function: Function::diatonic(key) };
        let pitch = PitchMemory::of_every_slice(slices, MemoryParams::default().of(&PITCH));
        let context = KeySliceContext::at((slices, &pitch), index, &reading, true);
        context_fit(&context, &RULES[0].default_params())
    }

    #[test]
    fn subdominant_chord_in_context_fits_the_home_key_better_than_its_own() {
        let slices = passage();
        assert!(fit(&slices, 4, "C") > fit(&slices, 4, "F"));
    }

    /// A passage in A minor without G sharp, i–v–iv–i, opening on the given voicing of the tonic triad.
    fn natural_minor_passage(opening: &[&str]) -> Vec<Slice> {
        let chords: [&[&str]; 4] = [opening, &["E", "G", "B"], &["D", "F", "A"], &["A", "C", "E"]];
        chords.iter().enumerate().map(|(i, names)| slice(4.0 * i as f64, names)).collect()
    }

    /// The same pitch classes fit A minor better when the piece opened on its tonic triad over A,
    /// since the natural minor profile then applies.
    #[test]
    fn a_natural_minor_passage_fits_better_once_the_minor_key_is_established() {
        let a_minor = Key::new(tpc_from_name("A").unwrap(), Mode::Minor);
        let established = fit_in(&natural_minor_passage(&["A", "C", "E"]), 3, a_minor);
        assert!(established > fit_in(&natural_minor_passage(&["C", "E", "A"]), 3, a_minor));
    }
}
