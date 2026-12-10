//! The new readings that the search proposes for a segment opening on a slice.

use super::candidate_cut::CandidateCut;
use super::chord_hooks::ChordSliceContext;
use super::key_contexts::KeySliceContext;
use super::key_hooks::RivalCandidate;
use super::model::{ChordSegment, Reading};
use super::moment::Moment;
use super::ruleset::RuleSet;
use super::search::Config;
use super::segment_extension::open_segment;
use crate::score::slicing::Slice;
use crate::theory::chord::Chord;

/// A score made of a part from each layer's rules.
#[derive(Clone, Copy, Default)]
pub struct LayerScores {
    pub chord: f32,
    pub key: f32,
}

impl LayerScores {
    pub fn total(self) -> f32 {
        self.chord + self.key
    }
}

/// A chord proposed for a segment opening on a slice.
pub struct ProposedChord {
    pub chord: Chord,
    /// The chord slice rules' score of the chord on the opening slice.
    pub fit: f32,
    /// The chord segment that the chord opens on the slice.
    pub segment: ChordSegment,
}

/// A new reading for a segment opening on a slice, with its fit to that slice.
pub struct Opening {
    pub reading: Reading,
    /// The slice rules' scores of the reading on the opening slice.
    pub fit: LayerScores,
    /// The index of the reading's chord in `Proposals::chords`.
    pub chord_index: usize,
}

pub struct Proposals {
    /// The chords proposed, in order and without repeats.
    pub chords: Vec<ProposedChord>,
    /// The new readings considered, best-fitting first, followed by the rival candidates of those.
    pub openings: Vec<Opening>,
    /// The readings that the limit on candidates dropped. `None` unless `Config::record_pruning` is set.
    pub cut: Option<CandidateCut>,
}

/// Proposes chords for a segment opening on the moment's slice, in order and without repeats.
pub fn propose_chords(moment: &Moment, rules: &RuleSet) -> Vec<ProposedChord> {
    let propose = |chord| propose_chord(chord, moment, rules);
    rules.chord.propose(moment.slices, moment.index).into_iter().map(propose).collect()
}

/// Proposes new readings of the proposed chords for a segment opening on the moment's slice,
/// and keeps the `Config::candidate_limit` that fit it best,
/// with the rival candidates that rules name for them.
pub fn propose(chords: Vec<ProposedChord>, moment: &Moment, rules: &RuleSet, config: &Config) -> Proposals {
    let fit = |reading: Reading| fit_opening(reading, &chords, moment, rules);
    let mut openings: Vec<Opening> = readings(&chords, moment.slice(), rules).into_iter().map(fit).collect();
    openings.sort_by(|a, b| b.fit.total().total_cmp(&a.fit.total()));
    let rest = openings.split_off(config.candidate_limit.min(openings.len()));
    let rivals = rival_candidates(&openings, moment.slice(), rules);
    let (mut named, dropped): (Vec<Opening>, Vec<Opening>) =
        rest.into_iter().partition(|opening| least_cost(&rivals, &opening.reading).is_some());
    for opening in &mut named {
        opening.fit.key -= least_cost(&rivals, &opening.reading).unwrap_or(0.0);
    }
    openings.extend(named);
    let cut = config.record_pruning.then(|| CandidateCut::of(&openings, &dropped));
    Proposals { chords, openings, cut }
}

fn propose_chord(chord: Chord, moment: &Moment, rules: &RuleSet) -> ProposedChord {
    let fit = rules.chord.score_slice(&ChordSliceContext::at(moment.slices, moment.index, chord, true));
    ProposedChord { chord, fit, segment: open_segment(chord, moment, rules) }
}

/// Returns every reading of a proposed chord in a proposed key that the interpreters allow,
/// without repeats.
fn readings(chords: &[ProposedChord], slice: &Slice, rules: &RuleSet) -> Vec<Reading> {
    let keys = rules.key.propose(slice);
    let mut readings: Vec<Reading> = Vec::new();
    for &ProposedChord { chord, .. } in chords {
        for &key in &keys {
            for interpret in &rules.key.interpreters {
                readings
                    .extend(interpret(key, chord).into_iter().map(|function| Reading { chord, function }));
            }
        }
    }
    // Listing readings by key first decides the order of readings that fit the slice equally well.
    readings.sort_by_key(|r| (r.function.key, r.chord, r.function.tonicized, r.function.category));
    readings.dedup();
    readings
}

fn fit_opening(reading: Reading, chords: &[ProposedChord], moment: &Moment, rules: &RuleSet) -> Opening {
    let chord_index =
        chords.binary_search_by_key(&reading.chord, |c| c.chord).expect("a reading's chord was proposed");
    let context = KeySliceContext::at(moment.heard(), moment.index, &reading, true);
    let fit = LayerScores { chord: chords[chord_index].fit, key: rules.key.score_slice(&context) };
    Opening { reading, fit, chord_index }
}

/// Returns the rival readings that the rival-candidate rules name for the openings.
fn rival_candidates(openings: &[Opening], slice: &Slice, rules: &RuleSet) -> Vec<RivalCandidate> {
    let rivals_of = |opening: &Opening| {
        let rules = rules.key.rival_candidate.iter();
        rules.filter_map(|(rival_of, params)| rival_of(&opening.reading, slice, params)).collect::<Vec<_>>()
    };
    openings.iter().flat_map(rivals_of).collect()
}

/// Returns the least cost at which a reading is named as a rival, whatever its category,
/// or `None` if it is not named.
fn least_cost(named: &[RivalCandidate], reading: &Reading) -> Option<f32> {
    let is_it = |r: &Reading| {
        r.function.key == reading.function.key
            && r.chord == reading.chord
            && r.function.tonicized == reading.function.tonicized
    };
    let costs = named.iter().filter(|rival| is_it(&rival.reading)).map(|rival| rival.cost);
    costs.min_by(f32::total_cmp)
}
