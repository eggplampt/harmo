//! Extends the hypotheses in the beam, and the chord hypotheses they read, by one more slice.

use super::chord_hooks::ChordSliceContext;
use super::hypothesis::Hypothesis;
use super::key_contexts::KeySliceContext;
use super::model::{ChordHypothesisId, ChordSegment, KeyHypothesisId, Reading};
use super::moment::Moment;
use super::parents::Level;
use super::pending::{Pending, PendingChordHypothesisId, Proposed};
use super::ruleset::RuleSet;
use super::search::DetailConfig;
use super::segment_extension::extend_segment;
use crate::theory::chord::Chord;
use std::collections::HashMap;
use std::ops::Range;

/// The chord hypotheses of the held hypotheses extended by a slice,
/// with the extensions that each held hypothesis reads, in order,
/// and the level at which each of its continuations is held.
pub struct ChordExtensions {
    pub pending: Proposed<ChordSegment, u32>,
    pub reads: Vec<Vec<(PendingChordHypothesisId, Level)>>,
}

/// Extends the chord hypothesis that each held hypothesis reads by the moment's slice.
/// Each chord hypothesis is extended once, however many hypotheses read it.
pub fn extend_chord_hypotheses(
    moment: &Moment,
    held: &[(KeyHypothesisId, Level)],
    rules: &RuleSet,
    detail: &DetailConfig,
) -> ChordExtensions {
    let mut extension = Extension {
        moment,
        rules,
        pending: Proposed::with_capacity(0),
        extended: HashMap::new(),
        chord_fits: HashMap::new(),
    };
    let extended: Vec<Range<u32>> =
        held.iter().map(|&(hypothesis, _)| extension.extend(hypothesis)).collect();
    let pending = extension.pending;
    let levels = |(added, &(_, level)): (Range<u32>, &(KeyHypothesisId, Level))| {
        pending.levels_of(added, level, detail)
    };
    let reads = extended.into_iter().zip(held).map(levels).collect();
    ChordExtensions { pending, reads }
}

/// Extends every held hypothesis by the moment's slice, each reading the extensions of its
/// chord hypothesis, at the level that `ChordExtensions` gives.
pub fn continuations(
    moment: &Moment,
    held: &[(KeyHypothesisId, Level)],
    chords: ChordExtensions,
    rules: &RuleSet,
) -> Pending {
    let mut pending = Pending {
        chord: chords.pending,
        key: Proposed::with_capacity(held.len()),
        detail: Proposed::with_capacity(0),
    };
    let mut key_fits: HashMap<Reading, f32> = HashMap::new();
    for (&(parent, _), all_reads) in held.iter().zip(chords.reads) {
        let hypothesis = *moment.layers.key.get(parent);
        let chord = moment.layers.chord.get(hypothesis.reads).unit.chord;
        let reading = Reading { chord, function: hypothesis.unit };
        let key_fit = *key_fits.entry(reading).or_insert_with(|| {
            rules.key.score_slice(&KeySliceContext::at(moment.slices, moment.index, &reading, false))
        });
        let segment = moment.layers.chord.get(hypothesis.reads).unit;
        let previous_key = (hypothesis.previous != KeyHypothesisId::NONE)
            .then(|| moment.layers.key.get(hypothesis.previous).unit.key);
        let held = held_dominant_probe(moment, &segment, &reading, previous_key);
        let (previous, unit, score) =
            (hypothesis.previous, hypothesis.unit, hypothesis.score + key_fit + held);
        for (reads, level) in all_reads {
            pending.at(level).add(Hypothesis { parent, previous, reads, unit, score });
        }
    }
    pending
}

/// The chord hypotheses extended so far, with the chord slice rules' scores already computed.
struct Extension<'a> {
    moment: &'a Moment<'a>,
    rules: &'a RuleSet,
    pending: Proposed<ChordSegment, u32>,
    /// The extension of each chord hypothesis extended so far.
    extended: HashMap<ChordHypothesisId, Range<u32>>,
    chord_fits: HashMap<Chord, f32>,
}

impl Extension<'_> {
    /// Returns the extension of the chord hypothesis that a hypothesis reads.
    fn extend(&mut self, hypothesis: KeyHypothesisId) -> Range<u32> {
        let reads = self.moment.layers.key.get(hypothesis).reads;
        let chord_fit = self.chord_fit(self.moment.layers.chord.get(reads).unit.chord);
        self.extend_chord_hypothesis(reads, chord_fit)
    }

    /// Returns the extension of a chord hypothesis by the slice, given its chord's fit to the slice.
    fn extend_chord_hypothesis(&mut self, id: ChordHypothesisId, chord_fit: f32) -> Range<u32> {
        if let Some(extended) = self.extended.get(&id) {
            return extended.clone();
        }
        let chord_hypothesis = self.moment.layers.chord.get(id);
        let next = Hypothesis {
            parent: id,
            previous: chord_hypothesis.previous,
            reads: self.moment.index as u32,
            unit: extend_segment(chord_hypothesis.unit, self.moment.slice(), self.rules),
            score: chord_hypothesis.score + chord_fit,
        };
        let extended = self.pending.add_with_rivals(next, &chord_hypothesis.unit.bass);
        self.extended.insert(id, extended.clone());
        extended
    }

    fn chord_fit(&mut self, chord: Chord) -> f32 {
        let (moment, rules) = (self.moment, self.rules);
        *self.chord_fits.entry(chord).or_insert_with(|| {
            rules.chord.score_slice(&ChordSliceContext::at(moment.slices, moment.index, chord, false))
        })
    }
}

/// A probe, not a rule: with `HARMO_HELD_DOMINANT=L,W[,home]` set, rewards a hypothesis reading its
/// chord as V, V7 or I64 of its own key, applied to nothing, by W per quarter note of each slice heard
/// once the chord has lasted L quarter notes. With `home`, only when the segment before was in the same key.
fn held_dominant_probe(
    moment: &Moment,
    segment: &ChordSegment,
    reading: &Reading,
    previous_key: Option<crate::theory::key::Key>,
) -> f32 {
    static SETTING: std::sync::OnceLock<Option<(f64, f32, bool)>> = std::sync::OnceLock::new();
    let setting = SETTING.get_or_init(|| {
        let text = std::env::var("HARMO_HELD_DOMINANT").ok()?;
        let parts: Vec<&str> = text.split(',').collect();
        Some((parts[0].parse().ok()?, parts[1].parse().ok()?, parts.get(2) == Some(&"home")))
    });
    let Some((length, weight, home)) = *setting else { return 0.0 };
    let function = reading.function;
    if function.tonicized.is_some() {
        return 0.0;
    }
    let (key, chord) = (function.key, reading.chord);
    use crate::theory::chord::Quality;
    let dominant =
        chord.root == key.tonic + 1 && matches!(chord.quality, Quality::Major | Quality::DominantSeventh);
    let six_four = chord.root == key.tonic
        && matches!(chord.quality, Quality::Major | Quality::Minor)
        && chord.inversion(segment.bass_tpc()) == 2;
    if !(dominant || six_four) || (home && previous_key.is_some_and(|k| k != key)) {
        return 0.0;
    }
    let slice = moment.slice();
    let elapsed = slice.start - moment.slices[segment.start as usize].start;
    if elapsed < length {
        return 0.0;
    }
    weight * slice.duration as f32
}
