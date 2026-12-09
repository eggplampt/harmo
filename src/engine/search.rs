//! The engine core:
//! a left-to-right beam search in which every slice either extends the current chord segment
//! or opens a new one with a freshly proposed reading.
//!
//! The search keeps two layers. The chord layer holds chord hypotheses (`ChordHypothesis`),
//! scored by the chord rules alone. The key layer holds key hypotheses (`KeyHypothesis`),
//! each of which reads one chord hypothesis's latest segment in a key
//! and is scored by the key layer's rules alone.
//! Several key hypotheses can share one chord hypothesis. A key hypothesis is a complete
//! interpretation, scored by the sum of its own score and its chord hypothesis's,
//! so the beam holds key hypotheses, and "hypothesis" alone means one of them.
//!
//! The beam at each slice is the set of interpretations a listener might hold at that moment.
//! Hypotheses that open the same reading at the same slice after the same chord hypothesis are one,
//! keeping the best history.

use super::candidate_cut::CandidateCut;
use super::chord_hooks::{ChordHistory, RivalKind};
use super::deferred_charge::{DeferredCharge, deferred_charges};
use super::exits::{chord_close, key_close};
use super::key_contexts::KeyHistory;
use super::key_reserve::{KeyReserve, ReserveMode, hypotheses_at, select_reserve};
use super::layers::Layers;
use super::model::KeyHypothesisId;
use super::moment::Moment;
use super::near_copies::{Recent, stretch_starts};
use super::parents::Level;
use super::pending::commit;
use super::pruning::{Pruned, prune_deferring, prune_detail};
use super::rule::Layer;
use super::ruleset::RuleSet;
use super::search_step::Search;
use super::search_timing::{SearchPart, SearchTiming, Stopwatch};
use crate::score::slicing::Slice;

#[derive(Clone, Debug)]
pub struct Config {
    /// Number of hypotheses kept after each slice.
    pub beam_width: usize,
    /// Number of chord hypotheses kept after each slice,
    /// each ranked by the best hypothesis that interprets it.
    /// Zero keeps every chord hypothesis that some kept hypothesis interprets.
    pub chord_hypothesis_width: usize,
    /// Number of new readings, ranked by their fit to the opening slice, considered per slice.
    pub candidate_limit: usize,
    /// Keeps the hypotheses that pruning drops at every slice, with the reason,
    /// for explaining why readings leave the beam.
    pub record_pruning: bool,
    /// Number of keys among the hypotheses that each new reading opens after:
    /// besides the hypothesis that leads into it best, the best one in each of up to
    /// `key_parents - 1` other keys. One opens each reading after the best alone.
    pub key_parents: usize,
    /// Where a segment opened after a parent in another key is held: with `Reading`, at the level of the
    /// hypothesis it competes with; with `Detail`, beside the beam at another level of detail.
    pub key_parent_kind: RivalKind,
    /// Number of chords among the hypotheses that each new reading opens after:
    /// besides the parents found by the rules and by key, the best hypothesis whose last segment
    /// holds each of up to `chord_parents - 1` other chords, counting its bass. One adds none.
    pub chord_parents: usize,
    /// Where a segment opened after a parent with another chord is held, as for `key_parent_kind`.
    pub chord_parent_kind: RivalKind,
    /// Number of histories among the hypotheses that each new reading opens after: besides the parents
    /// found otherwise, the best hypothesis that reads the music of the last `history_window` quarter notes
    /// otherwise than each of them, until `history_parents` such readings are represented. One adds none.
    pub history_parents: usize,
    /// How far back, in quarter notes, two hypotheses' readings are compared for `history_parents`.
    pub history_window: f64,
    /// Whether the readings compared for `history_parents` include each segment's key and function,
    /// or only its chord and bass.
    pub history_function: bool,
    /// Where a segment opened after a parent with another history is held, as for `key_parent_kind`.
    pub history_parent_kind: RivalKind,
    /// A round 35 probe, off at zero: instead of a fixed number of histories, each new reading also opens
    /// after the best hypothesis of every other reading of the recent music (compared as near-copies are,
    /// see `near_copies`) whose lead-in falls no more than this margin below the best parent's.
    pub history_parent_margin: f32,
    /// A round 35 probe, off by default: near-copies (see `near_copies`) over the last `history_window`
    /// quarter notes take one place in the beam, and one beside it: only the best of them is kept.
    pub near_copies: bool,
    /// A round 35 probe, off at zero: beyond the beam's width, the best hypothesis that reads each key
    /// not yet kept is also kept if its score falls no more than this margin below the best.
    pub plausible_key_margin: f32,
    /// As `plausible_key_margin`, for each chord with its bass not yet kept.
    pub plausible_chord_margin: f32,
    /// A round 12 probe, off by default: charges for a change of key that pruning leaves out for a while.
    pub deferred_charge: DeferredCharge,
    /// How many hypotheses are held at another level of detail than the beam's.
    pub detail: DetailConfig,
    /// Whether the best hypothesis in each key is also held beside the beam, off by default.
    pub key_reserve: KeyReserve,
}

/// The hypotheses held beside the beam at another level of detail:
/// those descending from a new segment opened after a rival of the `Detail` kind
/// (see `chord_hooks::RivalKind`), such as a brief chord that the beam hears as part of a longer one.
/// They never enter the beam, never lead a hypothesis of the beam, and take no part in the reading
/// at the moment, so the beam is the same with or without them.
/// Readings are offered from them beside the beam's.
/// They take part in the ranking at the end only when `ranked` is set.
#[derive(Clone, Copy, Debug)]
pub struct DetailConfig {
    /// The most hypotheses held at another level of detail after each slice.
    /// Zero holds none, and a segment opened after a rival of the `Detail` kind then joins the beam.
    pub width: usize,
    /// The most chord hypotheses that they may read (zero: no limit).
    pub chord_width: usize,
    /// Whether a hypothesis at another level of detail may itself open a segment after its rival
    /// of the `Detail` kind, or only after the best hypothesis held at that level.
    pub nested: bool,
    /// Whether the hypotheses held at another level of detail after the last slice
    /// compete with the beam's in the ranking at the end, so that one of them can become the reading ranked first at the end.
    pub ranked: bool,
}

impl DetailConfig {
    /// Holds no hypotheses at another level of detail.
    pub const OFF: DetailConfig = DetailConfig { width: 0, chord_width: 0, nested: false, ranked: false };
}

impl Config {
    /// Returns the most hypotheses of a layer that the beam may hold after each slice:
    /// for the top layer, the beam width. Zero sets no limit.
    pub fn width(&self, layer: Layer) -> usize {
        match layer {
            Layer::Chord => self.chord_hypothesis_width,
            Layer::Key => self.beam_width,
        }
    }
}

impl Default for Config {
    fn default() -> Config {
        Config {
            beam_width: 80,
            chord_hypothesis_width: 40,
            candidate_limit: 48,
            record_pruning: false,
            key_parents: 2,
            key_parent_kind: RivalKind::Detail,
            chord_parents: 1,
            chord_parent_kind: RivalKind::Detail,
            history_parents: 1,
            history_window: 8.0,
            history_function: true,
            history_parent_kind: RivalKind::Detail,
            history_parent_margin: 0.0,
            near_copies: false,
            plausible_key_margin: 0.0,
            plausible_chord_margin: 0.0,
            deferred_charge: DeferredCharge::default(),
            detail: DetailConfig { width: 64, chord_width: 32, nested: false, ranked: false },
            key_reserve: KeyReserve::OFF,
        }
    }
}

pub struct Analysis {
    /// Every hypothesis that survived pruning,
    /// and every chord hypothesis that one of them interprets.
    /// The key layer's ranking at each slice is the beam after it.
    pub layers: Layers,
    /// The settled reading: the hypotheses left at the end, best first, each with its score once its last segment
    /// is closed. They are ranked after the whole piece has been heard, so only reports that may use
    /// hindsight read them; what is heard at a moment is read through `Heard`.
    pub settled: Vec<(KeyHypothesisId, f32)>,
    /// The hypotheses dropped at each slice, best first. Empty unless `Config::record_pruning` is set.
    pub pruned: Vec<Vec<Pruned>>,
    /// The new readings that the limit on candidates dropped at each slice.
    /// Empty unless `Config::record_pruning` is set.
    pub candidate_cuts: Vec<CandidateCut>,
    /// The time the search spent on each layer's work.
    pub timing: SearchTiming,
}

pub fn analyze(slices: &[Slice], rules: &RuleSet, config: &Config) -> Analysis {
    let stretches = stretch_starts(slices);
    let mut search = Search { rules, config, stopwatch: Stopwatch::start(), stretches: &stretches };
    let mut layers = Layers::default();
    let (mut beam, mut detail): (Vec<KeyHypothesisId>, Vec<KeyHypothesisId>) = (Vec::new(), Vec::new());
    let mut reserve_count = 0;
    let (mut pruned, mut candidate_cuts) = (Vec::new(), Vec::new());
    for index in 0..slices.len() {
        let (pending, cut) = search.step(&Moment { slices, index, layers: &layers }, &beam, &detail);
        let moment = Moment { slices, index, layers: &layers };
        let deferred = if config.deferred_charge.horizon > 0.0 {
            deferred_charges(&pending, &moment, rules, config.deferred_charge)
        } else {
            Vec::new()
        };
        let recent = Recent {
            layers: &layers,
            slices,
            stretches: &stretches,
            at: index,
            window: config.history_window,
        };
        let (kept, dropped) = prune_deferring(&pending, config, &deferred, Some(&recent));
        let reserve = select_reserve(&pending, &kept, config.key_reserve);
        let reserved: Vec<usize> =
            reserve.iter().filter(|(level, _)| *level == Level::Detail).map(|&(_, index)| index).collect();
        let mut kept_detail = prune_detail(&pending, config, &reserved, Some(&recent), &kept);
        kept_detail.extend(hypotheses_at(&pending, &reserve));
        reserve_count = reserve.len();
        (beam, detail) = commit(&mut layers, &pending.chord, kept, kept_detail);
        if config.record_pruning {
            pruned.push(dropped);
            candidate_cuts.push(cut.unwrap_or_default());
        }
        search.stopwatch.lap(SearchPart::Shared);
    }
    let finalists: Vec<KeyHypothesisId> = if config.detail.ranked {
        [beam, detail.clone()].concat()
    } else {
        match config.key_reserve.mode {
            ReserveMode::Final => {
                beam.iter().chain(&detail[detail.len() - reserve_count..]).copied().collect()
            }
            _ => beam,
        }
    };
    let ranking = rank_final(slices, &layers, &finalists, rules);
    search.stopwatch.lap(SearchPart::Shared);
    Analysis { layers, settled: ranking, pruned, candidate_cuts, timing: search.stopwatch.timing() }
}

/// Ranks the hypotheses left at the end by their scores once their last segments are closed, best first.
fn rank_final(
    slices: &[Slice],
    layers: &Layers,
    beam: &[KeyHypothesisId],
    rules: &RuleSet,
) -> Vec<(KeyHypothesisId, f32)> {
    let end = slices.len();
    let finish = |hypothesis: KeyHypothesisId| {
        let (segment, key_hypothesis) = (layers.segment(hypothesis), layers.key.get(hypothesis));
        let chord_history = ChordHistory::new(layers, slices, key_hypothesis.reads);
        let chord = layers.chord.get(key_hypothesis.reads).score
            + chord_close(chord_history, &segment.heard, end, rules);
        let history = KeyHistory::new(layers, slices, hypothesis);
        let key = key_hypothesis.score + key_close(history, &segment, end, rules);
        (hypothesis, chord + key)
    };
    let mut ranking: Vec<(KeyHypothesisId, f32)> =
        beam.iter().map(|&hypothesis| finish(hypothesis)).collect();
    ranking.sort_by(|a, b| b.1.total_cmp(&a.1));
    ranking
}

#[cfg(test)]
#[path = "search_tests.rs"]
mod tests;
