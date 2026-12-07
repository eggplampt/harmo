//! Extends the hypotheses in the beam, and the chord hypotheses they read, by one more slice.

use super::chord_hooks::ChordSliceContext;
use super::hypothesis::Hypothesis;
use super::key_contexts::KeySliceContext;
use super::model::{ChordHypothesisId, ChordSegment, KeyHypothesisId, Reading};
use super::moment::Moment;
use super::pending::{Pending, PendingChordHypothesisId, Proposed};
use super::ruleset::RuleSet;
use super::segment_extension::extend_segment;
use crate::theory::chord::Chord;
use std::collections::HashMap;
use std::ops::Range;

/// The chord hypotheses of the beam extended by a slice,
/// with the extension that each hypothesis in the beam reads, in beam order.
pub struct ChordExtensions {
    pub pending: Proposed<ChordSegment, u32>,
    pub reads: Vec<Range<u32>>,
}

/// Extends the chord hypothesis that each hypothesis in the beam reads by the moment's slice.
/// Each chord hypothesis is extended once, however many hypotheses read it.
pub fn extend_chord_hypotheses(
    moment: &Moment,
    beam: &[KeyHypothesisId],
    rules: &RuleSet,
) -> ChordExtensions {
    let mut extension = Extension {
        moment,
        rules,
        pending: Proposed::with_capacity(0),
        extended: HashMap::new(),
        chord_fits: HashMap::new(),
    };
    let reads = beam.iter().map(|&hypothesis| extension.extend(hypothesis)).collect();
    ChordExtensions { pending: extension.pending, reads }
}

/// Extends every hypothesis in the beam by the moment's slice,
/// each reading the extension of its chord hypothesis.
pub fn continuations(
    moment: &Moment,
    beam: &[KeyHypothesisId],
    chords: ChordExtensions,
    rules: &RuleSet,
) -> Pending {
    let mut key = Proposed::with_capacity(beam.len());
    let mut key_fits: HashMap<Reading, f32> = HashMap::new();
    for (&parent, all_reads) in beam.iter().zip(chords.reads) {
        let hypothesis = *moment.layers.key.get(parent);
        let chord = moment.layers.chord.get(hypothesis.reads).unit.chord;
        let reading = Reading { chord, function: hypothesis.unit };
        let key_fit = *key_fits.entry(reading).or_insert_with(|| {
            rules.key.score_slice(&KeySliceContext::at(moment.slices, moment.index, &reading, false))
        });
        let (previous, unit, score) = (hypothesis.previous, hypothesis.unit, hypothesis.score + key_fit);
        for reads in all_reads.map(PendingChordHypothesisId::new) {
            key.add(Hypothesis { parent, previous, reads, unit, score });
        }
    }
    Pending { chord: chords.pending, key, detail: Proposed::with_capacity(0) }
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
