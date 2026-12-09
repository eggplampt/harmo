//! Loads benchmark pieces once and evaluates rule sets on them in parallel.

use super::cadence_labels::{CadenceLabels, load_cadence_labels};
use super::cadence_match::{PieceCadences, count_cadences};
use super::cadence_offered::count_offered;
use super::calibration::{Calibration, calibration};
use super::closure_counts::PieceClosure;
use super::committed_key_counts::{CommittedKeyCounts, committed_key_counts};
use super::equivalence::{Equivalences, ExpertEquivalents, ExpertView, FrameSounds, Judging};
use super::equivalence_detail::JudgedReading;
use super::figure_offers::FigureOffers;
use super::frames::{FRAME, frame_labels, frame_slices};
use super::groundtruth::load_labels;
use super::interpretive_spans::{InterpretiveSpans, interpretive_spans};
use super::key_status_counts::{KeyStatusCounts, key_status_frames, piece_key_status};
use super::layer_frames::layer_frames;
use super::layer_offers::LayerOffers;
use super::manifest::{Manifest, ManifestPiece};
use super::metrics::{Accuracy, Agreement, EquivalentMatches};
use super::offer_delay::{OfferDelays, offer_delays};
use super::offer_filter::{Candidate, OfferFilter, is_left_out};
use super::offer_pool::OfferPool;
use super::offer_related_keys::RelatedKeyOffers;
use super::offered_counts::{OfferedCounts, offered_counts};
use super::phrase_labels::{load_phrase_ends, load_second_phrase_ends};
use super::phrase_match::{HeardCadences, PiecePhrases, piece_phrases, second_analyst};
use super::practical_counts::PracticalCounts;
use super::practical_tally::{PieceExperts, practical_counts};
use super::revision_window::revision_window;
use super::stability::{Stability, StabilitySources, stability};
use super::surface_counts::{AnalysisFrames, SurfaceCounts, count_surface};
use super::surface_fit::SurfaceClass;
use super::surface_split::surface_classes;
use crate::cadence::reader::cadences_top;
use crate::engine::history::segment_at;
use crate::engine::model::{Function, KeyHypothesisId};
use crate::engine::path::segments_of;
use crate::engine::ranking::Ranking;
use crate::engine::ruleset::RuleSet;
use crate::engine::search::{Analysis, Config, analyze};
use crate::engine::search_timing::SearchTiming;
use crate::heard::Heard;
use crate::phrase::Evidence;
use crate::phrase::listener::{HeardNow, hear_now};
use crate::phrase::melody::{MelodyNote, melody_of};
use crate::phrase::reader::Music;
use crate::score::model::Measure;
use crate::score::musicxml::read_score;
use crate::score::slicing::{Slice, slice_score};
use crate::theory::label::Label;
use rayon::prelude::*;
use serde::Serialize;
use std::time::Instant;

/// A piece ready for evaluation: sliced score plus frame labels from each analyst ("main" first).
pub struct BenchPiece {
    pub id: String,
    pub sets: Vec<String>,
    pub slices: Vec<Slice>,
    pub measures: Vec<Measure>,
    pub analyses: Vec<(String, Vec<Option<Label>>)>,
    /// What sounds at each frame.
    pub sounds: FrameSounds,
    /// What each analysis implies about equivalent labels, in the order of `analyses`.
    pub equivalents: Vec<ExpertEquivalents>,
    /// The piece's labeled cadences or phrase endings, if it has any.
    pub cadence_labels: Option<CadenceLabels>,
    /// The times of the piece's labeled phrase endings, if it has any.
    pub phrase_ends: Option<Vec<f64>>,
    /// The times of the phrase endings that a second analyst marks, if one does.
    pub second_phrase_ends: Option<Vec<f64>>,
    /// The melody whose gaps the phrase reader reads.
    pub melody: Vec<MelodyNote>,
    /// Whether the notes under the main analysis's label spell its chord, at each labelled frame.
    pub surface: Vec<Option<SurfaceClass>>,
}

impl BenchPiece {
    /// Returns the main analysis's frame labels, and the second analysis's if the piece has one.
    pub fn analysis_frames(&self) -> AnalysisFrames<'_> {
        (&self.analyses[0].1, self.analyses.get(1).map(|(_, labels)| labels.as_slice()))
    }

    /// Returns the analysis at `index` with what is needed to judge equivalent labels against it.
    pub fn expert_view(&self, index: usize, judging: Judging) -> ExpertView<'_> {
        ExpertView {
            labels: &self.analyses[index].1,
            equivalents: &self.equivalents[index],
            sounds: &self.sounds,
            judging,
        }
    }
}

#[derive(Clone, Debug)]
pub struct EvalConfig {
    pub engine: Config,
    /// At most this many distinct readings are offered...
    pub offer_count: usize,
    /// ...taken from the hypotheses within this score margin of the best.
    pub offer_margin: f32,
    /// Readings are offered as the beam stood this many quarter notes after the moment in question,
    /// modeling a listener who has heard a little further.
    pub offer_lag: f64,
    /// The readings offered are judged, for the figures that decide whether a change is kept,
    /// as the beam stood this many quarter notes after the moment: once they have settled.
    pub settled_lag: f64,
    /// The equivalents measure counts a label
    /// as right when it matches the expert's within this many quarter notes.
    pub timing_tolerance: f64,
    /// The equivalents measure counts a brief chord that embellishes another
    /// as a matter of the level of detail when it lasts at most this many quarter notes.
    pub detail_limit: f64,
    /// The pivot equivalence counts a chord named in the other key of a change of key
    /// when the two readings' changes lie at most this many quarter notes apart.
    pub pivot_limit: f64,
    /// The equivalences that the equivalents measure applies.
    pub equivalences: Equivalences,
    /// Whether to measure how soon each expert reading is offered (see `offer_delay`).
    pub measure_offer_delays: bool,
    /// When keys are offered on their own (see `layer_offers`), the most a key's shortfall may be.
    pub key_offer_margin: f32,
    /// When chords are offered on their own, the most a chord's shortfall may be.
    pub chord_offer_margin: f32,
    /// When numerals are built from the keys and chords offered,
    /// the most their combined shortfall may be.
    pub numeral_offer_margin: f32,
    /// A span is marked open to interpretation when the joint list offered for its first slice,
    /// taken within this margin instead of the offer margin, holds another reading.
    pub interpretive_margin: f32,
    /// Whether to measure how often readings at each score gap match an analyst
    /// (see `calibration`), and how many spans would be marked open at several margins
    /// (see `interpretive_spans`).
    pub measure_calibration: bool,
    /// Whether to detect cadences in the key layer's readings and compare them with the labels
    /// (see `cadence_match`), and likewise phrase endings (see `phrase_match`).
    pub measure_cadences: bool,
    /// Which figures heard at the beat are added to the chords offered (see `figure_offers`).
    pub figure_offers: FigureOffers,
    /// Which alternatives are left out of the joint list (see `offer_filter`).
    pub offer_filter: OfferFilter,
    /// Which alternatives in a closely related key are offered beyond the offer margin (see `offer_related_keys`).
    pub related_key_offers: RelatedKeyOffers,
    /// Which keys in a closely related key are offered by layer beyond the key margin (round 38 trial forms):
    /// 0 none; 1 in the places left free; 2 as 1, with the readings themselves among the numerals; 3 the best
    /// of them where the key layer offers one key alone.
    pub related_key_layer: u8,
}

/// The default timing tolerance of the equivalents measure, an eighth note.
/// No source gives a value; it was chosen from measurements on `tune` at a sixteenth,
/// an eighth and a quarter note, recorded in docs/measures.md.
pub const TIMING_TOLERANCE: f64 = 0.5;

/// The default limit of the level-of-detail equivalence, in quarter notes,
/// chosen from measurements on `tune` recorded in docs/measures.md.
pub const DETAIL_LIMIT: f64 = 1.0;

/// The default delay, in quarter notes, at which the readings offered are judged once settled: two bars of 4/4.
pub const SETTLED_LAG: f64 = 8.0;

/// The default limit of the pivot equivalence, in quarter notes,
/// chosen from measurements on `tune` recorded in docs/measures.md.
pub const PIVOT_LIMIT: f64 = 8.0;

impl EvalConfig {
    /// Returns how the equivalents measure judges labels, in frames.
    pub fn judging(&self) -> Judging {
        let frames = |quarters: f64| (quarters / FRAME).round() as usize;
        Judging {
            reach: frames(self.timing_tolerance),
            detail_frames: frames(self.detail_limit),
            pivot_frames: frames(self.pivot_limit),
            equivalences: self.equivalences,
            inversion_heard: false,
        }
    }
}

impl Default for EvalConfig {
    fn default() -> EvalConfig {
        EvalConfig {
            engine: Config::default(),
            // The margins were chosen from the calibration on `tune`, as docs/search.md's Settings records:
            // the offer margins at a match rate of 2%, the interpretive margin at 5%.
            // The chord margin was then narrowed from 2.5 to 2.0 to hold the mean number of chords offered
            // when the figure heard at the beat joined them (docs/design/figures.md).
            offer_count: 4,
            offer_margin: 1.75,
            offer_lag: 2.0,
            settled_lag: SETTLED_LAG,
            timing_tolerance: TIMING_TOLERANCE,
            detail_limit: DETAIL_LIMIT,
            pivot_limit: PIVOT_LIMIT,
            equivalences: Equivalences::ALL,
            measure_offer_delays: false,
            key_offer_margin: 2.5,
            chord_offer_margin: 2.0,
            numeral_offer_margin: 1.75,
            interpretive_margin: 1.0,
            measure_calibration: false,
            measure_cadences: false,
            figure_offers: FigureOffers::Leader,
            offer_filter: OfferFilter::UnheardSeventhOnFirstChordInPlace,
            related_key_offers: RelatedKeyOffers::BestTonicizationBesideLoneFirst,
            related_key_layer: 0,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct PieceResult {
    pub id: String,
    pub sets: Vec<String>,
    pub slices: usize,
    pub seconds: f64,
    pub accuracy: Accuracy,
    pub agreement: Option<Agreement>,
    /// How soon each expert reading was offered, when measured.
    #[serde(skip)]
    pub offer_delays: Option<OfferDelays>,
    /// How far before the end of the piece the hypotheses left at the end part (see `revision_window`),
    /// in quarter notes, or `None` if the search left none.
    pub revision_window: Option<f64>,
    pub stability: Stability,
    /// How often the key held at the moment is open, and how often it is right when open and when settled.
    pub key_status: KeyStatusCounts,
    /// The committed key at the time beside the key at the time of the best hypothesis.
    #[serde(skip)]
    pub committed_key: CommittedKeyCounts,
    /// How often readings at each score gap match the main analyst, when measured.
    #[serde(skip)]
    pub calibration: Option<Calibration>,
    /// How many spans of the reading ranked first at the end would be marked open at each margin, when measured.
    #[serde(skip)]
    pub interpretive_spans: Option<InterpretiveSpans>,
    /// The cadences detected and how they compare with the labels, when measured.
    #[serde(skip)]
    pub cadences: Option<PieceCadences>,
    /// The phrase endings placed and how they compare with the labels, when measured on a piece that has some.
    #[serde(skip)]
    pub phrases: Option<PiecePhrases>,
    /// The counts behind the piece's cadence and phrase figures, when measured.
    #[serde(skip)]
    pub closure: Option<PieceClosure>,
    /// The first-ranked reading's accuracy in each class of the surface split.
    pub surface: SurfaceCounts,
    /// The practical verdicts on the reading ranked first at the end and on the reading at the time.
    pub practical: PracticalCounts,
    /// The practical verdicts on the readings offered once settled (see `EvalConfig::settled_lag`).
    pub offered: OfferedCounts,
    pub timing: Timing,
}

/// Seconds spent on one piece in each part of its evaluation, and the size of its search.
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct Timing {
    pub search: f64,
    /// The search divided between the chord layer's work, the key layer's and the work shared by both.
    pub search_parts: SearchTiming,
    /// Offering keys, chords and numerals one layer at a time.
    pub layers: f64,
    /// Offering the readings once settled and judging them.
    pub settled: f64,
    /// The number of hypotheses that the search kept, over all slices.
    pub hypotheses: usize,
    /// The number of chord hypotheses that the search kept, over all slices.
    pub chord_hypotheses: usize,
}

/// Loads pieces in parallel, returning the loaded pieces and (piece id, error) pairs for failures.
pub fn load_pieces(
    manifest: &Manifest,
    selected: &[&ManifestPiece],
) -> (Vec<BenchPiece>, Vec<(String, String)>) {
    let results: Vec<Result<BenchPiece, (String, String)>> =
        selected.par_iter().map(|p| load_piece(manifest, p).map_err(|e| (p.id.clone(), e))).collect();
    let mut pieces = Vec::new();
    let mut errors = Vec::new();
    for result in results {
        match result {
            Ok(piece) => pieces.push(piece),
            Err(error) => errors.push(error),
        }
    }
    (pieces, errors)
}

fn load_piece(manifest: &Manifest, entry: &ManifestPiece) -> Result<BenchPiece, String> {
    let score = read_score(&manifest.root.join(&entry.score))?;
    let mut analyses = Vec::new();
    for (analyst, path) in &entry.analyses {
        let labels = load_labels(&manifest.root.join(path), &score)?;
        analyses.push((analyst.clone(), frame_labels(&labels, score.end())));
    }
    analyses.sort_by_key(|(analyst, _)| analyst != "main");
    if analyses.first().is_none_or(|(analyst, _)| analyst != "main") {
        return Err("no main analysis".into());
    }
    let cadence_labels = load_cadence_labels(&manifest.root, entry, &score)?;
    let phrase_ends = load_phrase_ends(&manifest.root, entry, &score)?;
    let second_phrase_ends = load_second_phrase_ends(&manifest.root, entry, &score)?;
    let slices = slice_score(&score);
    let melody = melody_of(&score);
    let sounds = FrameSounds::new(&slices, &frame_slices(&slices, analyses[0].1.len()));
    let equivalents = analyses.iter().map(|(_, labels)| ExpertEquivalents::new(labels, &sounds)).collect();
    let surface = surface_classes(&slices, &analyses[0].1);
    Ok(BenchPiece {
        id: entry.id.clone(),
        sets: entry.sets.clone(),
        slices,
        measures: score.measures,
        analyses,
        sounds,
        equivalents,
        cadence_labels,
        phrase_ends,
        second_phrase_ends,
        melody,
        surface,
    })
}

pub fn evaluate(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<PieceResult> {
    pieces.par_iter().map(|piece| evaluate_piece(piece, rules, config)).collect()
}

pub fn evaluate_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> PieceResult {
    let started = Instant::now();
    super::oracle::install(piece);
    let analysis = analyze(&piece.slices, rules, &config.engine);
    let search = started.elapsed().as_secs_f64();
    let top = top_frames(&analysis, piece);
    let offered = offered_frames(&analysis, piece, top.len(), config);
    let now = now_frames(&analysis, piece, top.len(), config);
    let main = piece.expert_view(0, config.judging());
    let (top_reading, now_reading) = (JudgedReading::new(&top), JudgedReading::new(&now));
    let mut accuracy = Accuracy::default();
    for (frame, truth) in piece.analyses[0].1.iter().enumerate() {
        if let Some(truth) = truth {
            accuracy.add_frame(top[frame].as_ref(), &offered[frame], now[frame].as_ref(), truth);
            let credit = |reading: &JudgedReading| main.credit_in(reading, frame);
            let is_key_credited = main.is_key_credited_in(&top_reading, frame);
            accuracy.add_equivalence(credit(&top_reading), credit(&now_reading), is_key_credited);
        }
    }
    let layers_started = Instant::now();
    let layers = layer_frames(&analysis, piece, top.len(), config);
    let layers_seconds = layers_started.elapsed().as_secs_f64();
    let settled_started = Instant::now();
    let offered_settled = settled_counts(&analysis, piece, top.len(), config);
    let timing = Timing {
        search,
        layers: layers_seconds,
        settled: settled_started.elapsed().as_secs_f64(),
        search_parts: analysis.timing,
        hypotheses: analysis.layers.key.hypotheses.len(),
        chord_hypotheses: analysis.layers.chord.hypotheses.len(),
    };
    let agreement = (piece.analyses.len() >= 2)
        .then(|| agreement(piece, (&top, &now, &offered), &layers, config.judging()));
    let offer_delays = config.measure_offer_delays.then(|| offer_delays(&analysis, piece, config));
    let key_status = key_status_frames(&analysis, piece, top.len(), config);
    let sources =
        StabilitySources { expert: &piece.analyses[0].1, now: &now, top: &top, key_status: &key_status };
    let committed_key = committed_key_counts(&analysis, piece, &now, config);
    let stability = Stability {
        committed_key: committed_key.committed[0],
        ..stability(&analysis, piece, &sources, config)
    };
    let (cadences, phrases, closure) = match config.measure_cadences {
        true => piece_cadences(&analysis, piece, config),
        false => (None, None, None),
    };
    PieceResult {
        id: piece.id.clone(),
        sets: piece.sets.clone(),
        slices: piece.slices.len(),
        seconds: started.elapsed().as_secs_f64(),
        accuracy,
        agreement,
        offer_delays,
        revision_window: revision_window(&analysis, &piece.slices),
        stability,
        key_status: piece_key_status(piece, &now, &key_status, config.interpretive_margin),
        committed_key,
        calibration: config.measure_calibration.then(|| calibration(&analysis, piece, config)),
        interpretive_spans: config
            .measure_calibration
            .then(|| interpretive_spans(&analysis, &piece.slices, config)),
        cadences,
        phrases,
        closure,
        surface: count_surface(&piece.surface, &top, piece.analysis_frames()),
        practical: practical_counts(&analysis, piece, (&top, &offered), config),
        offered: offered_settled,
        timing,
    }
}

/// Judges the readings offered at each frame as the beam stood `EvalConfig::settled_lag` quarter notes later.
fn settled_counts(
    analysis: &Analysis,
    piece: &BenchPiece,
    count: usize,
    config: &EvalConfig,
) -> OfferedCounts {
    let settled = EvalConfig { offer_lag: config.settled_lag, ..config.clone() };
    let offered = offered_frames(analysis, piece, count, &settled);
    offered_counts(&PieceExperts::new(piece, config), &offered)
}

/// Detects the cadences of the readings held at each moment and of the reading ranked first at the end, and places phrase
/// endings from them, comparing both with the piece's labels and, where a second analyst marks phrase
/// endings, with that analyst's.
fn piece_cadences(
    analysis: &Analysis,
    piece: &BenchPiece,
    config: &EvalConfig,
) -> (Option<PieceCadences>, Option<PiecePhrases>, Option<PieceClosure>) {
    let labels = piece.cadence_labels.as_ref();
    let count = |cadences: &[crate::cadence::Cadence]| count_cadences(labels, cadences, &piece.slices);
    let moments = Heard::moments(analysis, &piece.slices, config.offer_lag);
    let moments = moments.map(|heard| heard.with_score(&piece.melody, &piece.measures));
    let evidences: Vec<Evidence> = Evidence::ADDED.iter().map(|&(_, evidence)| evidence).collect();
    let HeardNow { cadences: now, endings } = hear_now(moments, config.offer_lag, &evidences);
    let now_endings: Vec<Vec<usize>> =
        endings.iter().map(|heard| heard.iter().map(|ending| ending.slice).collect()).collect();
    let top = cadences_top(analysis, &piece.slices, config.offer_lag);
    let bars = piece.measures.len() as u64;
    let offered = count_offered(analysis, &piece.slices, config, labels);
    let cadences =
        PieceCadences { bars, source: labels.map(|l| l.source), now: count(&now), top: count(&top), offered };
    let heard = HeardCadences { now_endings: &now_endings, now: &now, top: &top };
    let music = Music { slices: &piece.slices, melody: &piece.melody };
    let phrases = piece.phrase_ends.as_ref().map(|ends| piece_phrases(&music, ends, &heard, bars));
    let second = piece
        .phrase_ends
        .as_ref()
        .zip(piece.second_phrase_ends.as_ref())
        .map(|(first, second)| second_analyst(&music, (first, second), &heard));
    let closure = PieceClosure::of(&cadences, phrases.as_ref(), second);
    (Some(cadences), phrases, Some(closure))
}

/// Returns the label of the hypothesis ranked first at the end at each frame of the piece.
pub fn top_frames(analysis: &Analysis, piece: &BenchPiece) -> Vec<Option<Label>> {
    let count = piece.analyses[0].1.len();
    let top = analysis
        .settled
        .first()
        .map(|&(hypothesis, _)| hypothesis_frames(analysis, piece, hypothesis, count));
    top.unwrap_or_else(|| vec![None; count])
}

pub fn hypothesis_frames(
    analysis: &Analysis,
    piece: &BenchPiece,
    hypothesis: KeyHypothesisId,
    count: usize,
) -> Vec<Option<Label>> {
    let segments = segments_of(analysis, &piece.slices, hypothesis);
    let timed: Vec<_> = segments.iter().map(|s| (s.start, Some(s.label))).collect();
    let mut frames = frame_labels(&timed, count as f64 * FRAME);
    frames.resize(count, None);
    frames
}

/// A label, or none, for each frame of a piece.
type FrameLabels = [Option<Label>];

/// Compares the engine's first-ranked, in-the-moment and offered readings with every pair of analysts of the piece.
fn agreement(
    piece: &BenchPiece,
    (top, now, offered): (&FrameLabels, &FrameLabels, &[Vec<Label>]),
    layers: &[LayerOffers],
    judging: Judging,
) -> Agreement {
    let mut agreement = Agreement::default();
    let count = piece.analyses.len();
    let readings: Vec<JudgedReading> = piece.analyses.iter().map(|(_, l)| JudgedReading::new(l)).collect();
    let (top_reading, now_reading) = (JudgedReading::new(top), JudgedReading::new(now));
    for (i, j) in (0..count).flat_map(|i| (i + 1..count).map(move |j| (i, j))) {
        let (first, second) = (piece.expert_view(i, judging), piece.expert_view(j, judging));
        let analysts = AnalystPair { views: [&first, &second], readings: [&readings[i], &readings[j]] };
        for frame in 0..top.len() {
            if let (Some(a), Some(b)) = (&first.labels[frame], &second.labels[frame]) {
                let is_credited = |view: &ExpertView, label: &Label| view.credit(label, frame).is_some();
                let offers = |view: &ExpertView| offered[frame].iter().any(|o| is_credited(view, o));
                let judged =
                    |view: &ExpertView, reading: &JudgedReading| view.credit_in(reading, frame).is_some();
                let equivalents = EquivalentMatches {
                    analysts: analysts.agree(frame, judging.equivalences),
                    top_first: judged(&first, &top_reading),
                    top_second: judged(&second, &top_reading),
                    now_first: judged(&first, &now_reading),
                    offers_first: offers(&first),
                    offers_second: offers(&second),
                };
                let (top, now) = (top[frame].as_ref(), now[frame].as_ref());
                agreement.add_frame((top, now), &offered[frame], (a, b), equivalents);
                agreement.peer.add_frame(top, (a, b), equivalents);
                agreement.layers.add_frame(&layers[frame], (a, b));
                agreement
                    .practice
                    .add_frame(|equivalences| analysts.agree(frame, equivalences), judging.equivalences);
            }
        }
    }
    agreement
}

/// Two analyses of a piece, each judged as a reading against the other.
struct AnalystPair<'a> {
    views: [&'a ExpertView<'a>; 2],
    readings: [&'a JudgedReading<'a>; 2],
}

impl AnalystPair<'_> {
    /// Reports whether the two analysts agree at the frame under the given equivalences,
    /// either one's label counting as an equivalent of the other's.
    fn agree(&self, frame: usize, equivalences: Equivalences) -> bool {
        let judged = |view: &ExpertView, reading: &JudgedReading| {
            let view = ExpertView { judging: Judging { equivalences, ..view.judging }, ..*view };
            view.credit_in(reading, frame).is_some()
        };
        judged(self.views[0], self.readings[1]) || judged(self.views[1], self.readings[0])
    }
}

/// Returns, for each frame, the distinct readings of its slice held
/// by the leading hypotheses of the beam a short time later (see `EvalConfig::offer_lag`).
pub fn offered_frames(
    analysis: &Analysis,
    piece: &BenchPiece,
    count: usize,
    config: &EvalConfig,
) -> Vec<Vec<Label>> {
    let slices = &piece.slices;
    let per_slice: Vec<Vec<Label>> =
        (0..slices.len()).map(|i| offered_at(analysis, slices, i, config)).collect();
    slice_values_by_frame(slices, count, &per_slice)
}

/// Returns, for each frame, the reading of its slice held by the best hypothesis
/// of the beam a short time later (see `EvalConfig::offer_lag`):
/// the reading a listener would hold at that moment.
pub fn now_frames(
    analysis: &Analysis,
    piece: &BenchPiece,
    count: usize,
    config: &EvalConfig,
) -> Vec<Option<Label>> {
    let slices = &piece.slices;
    let per_slice: Vec<Option<Label>> =
        (0..slices.len()).map(|i| now_at(analysis, slices, i, config)).collect();
    slice_values_by_frame(slices, count, &per_slice)
}

pub(super) fn slice_values_by_frame<T: Clone + Default>(
    slices: &[Slice],
    count: usize,
    per_slice: &[T],
) -> Vec<T> {
    let value_at = |slice: usize| per_slice.get(slice).cloned().unwrap_or_default();
    frame_slices(slices, count).into_iter().map(value_at).collect()
}

/// Returns the beam as it stood `lag` quarter notes after the slice `at` began, best first.
pub fn lagged_beam(analysis: &Analysis, slices: &[Slice], at: usize, lag: f64) -> Option<Ranking<Function>> {
    analysis.layers.key.ranking(lagged_slice(slices, at, lag))
}

pub use crate::heard::lagged_slice;

fn offered_at(analysis: &Analysis, slices: &[Slice], at: usize, config: &EvalConfig) -> Vec<Label> {
    let heard = Heard::at(analysis, slices, at, config.offer_lag);
    OfferPool::heard(&heard).map_or(vec![], |pool| offered_from(&heard, &pool, config))
}

/// Returns the distinct readings of the slice heard now that `pool` offers under the offer count and margin.
pub fn offered_from(heard: &Heard, pool: &OfferPool, config: &EvalConfig) -> Vec<Label> {
    offered_holders(heard, pool, config).into_iter().map(|(_, label)| label).collect()
}

/// Returns the readings that `offered_from` gives, best first,
/// each with the best hypothesis of `pool` holding it.
pub fn offered_holders(
    heard: &Heard,
    pool: &OfferPool,
    config: &EvalConfig,
) -> Vec<(KeyHypothesisId, Label)> {
    if matches!(
        config.related_key_offers,
        RelatedKeyOffers::CloseInFreePlaces
            | RelatedKeyOffers::CloseBesideLoneFirst
            | RelatedKeyOffers::BestCloseBesideLoneFirst
            | RelatedKeyOffers::BestTonicizationBesideLoneFirst
    ) {
        return offered_in_free_places(heard, pool, config);
    }
    let mut offered: Vec<(KeyHypothesisId, Label)> = Vec::new();
    // Readings left out that still take up a place in the list, under a filter that holds places.
    let mut held_places: Vec<Label> = Vec::new();
    for (hypothesis, label) in offer_candidates(heard, pool, config) {
        if offered.len() + held_places.len() == config.offer_count {
            break;
        }
        let candidate = Candidate { hypothesis, label: &label, at: heard.now() };
        let is_new = !offered.iter().any(|(_, seen)| *seen == label) && !held_places.contains(&label);
        if !is_new {
            continue;
        }
        if !is_left_out(heard, config.offer_filter, &candidate, &offered) {
            offered.push((hypothesis, label));
        } else if config.offer_filter.holds_place() {
            held_places.push(label);
        }
    }
    offered
}

/// Returns the readings offered within the offer margin, with readings of the first reading's chord in a closely
/// related key beyond it in the places left free, as the form of `related_key_offers` allows,
/// and every reading in such a key listed right after the first.
fn offered_in_free_places(
    heard: &Heard,
    pool: &OfferPool,
    config: &EvalConfig,
) -> Vec<(KeyHypothesisId, Label)> {
    let within = EvalConfig { related_key_offers: RelatedKeyOffers::Off, ..config.clone() };
    let mut offered = offered_holders(heard, pool, &within);
    let Some((_, first)) = offered.first().cloned() else { return offered };
    let form = config.related_key_offers;
    let is_beside_lone = matches!(
        form,
        RelatedKeyOffers::CloseBesideLoneFirst
            | RelatedKeyOffers::BestCloseBesideLoneFirst
            | RelatedKeyOffers::BestTonicizationBesideLoneFirst
    );
    if is_beside_lone && offered.len() > 1 {
        return offered;
    }
    let is_best_only = matches!(
        form,
        RelatedKeyOffers::BestCloseBesideLoneFirst | RelatedKeyOffers::BestTonicizationBesideLoneFirst
    );
    let count = if is_best_only { 2 } else { config.offer_count };
    let count = count.min(config.offer_count);
    for &hypothesis in &pool.hypotheses {
        if offered.len() >= count {
            break;
        }
        let gap = pool.best - heard.score(hypothesis);
        let Some(label) = heard.reading_at(hypothesis, heard.now()) else { continue };
        if gap > config.offer_margin
            && form.admits(&label, &first, gap)
            && !offered.iter().any(|(_, seen)| *seen == label)
        {
            offered.push((hypothesis, label));
        }
    }
    let rest = offered.split_off(1);
    let (close, others): (Vec<_>, Vec<_>) = rest
        .into_iter()
        .partition(|(hypothesis, label)| form.admits(label, &first, pool.best - heard.score(*hypothesis)));
    offered.into_iter().chain(close).chain(others).collect()
}

/// Returns the readings of the hypotheses of `pool` that may be offered, each with its hypothesis, in the order
/// they are offered: by score, within the offer margin, with those that the form of `related_key_offers` admits
/// beyond it, listed right after the first reading where the form says so.
fn offer_candidates(heard: &Heard, pool: &OfferPool, config: &EvalConfig) -> Vec<(KeyHypothesisId, Label)> {
    let form = config.related_key_offers;
    let reading = |hypothesis: KeyHypothesisId| heard.reading_at(hypothesis, heard.now());
    if form == RelatedKeyOffers::Off {
        let within = pool.within(heard, config.offer_margin);
        return within.filter_map(|hypothesis| Some((hypothesis, reading(hypothesis)?))).collect();
    }
    let first = pool.hypotheses.first().and_then(|&first| reading(first));
    let mut close = Vec::new();
    let mut others = Vec::new();
    for &hypothesis in &pool.hypotheses {
        let Some(label) = reading(hypothesis) else { continue };
        let gap = pool.best - heard.score(hypothesis);
        let is_related = first.as_ref().is_some_and(|first| form.admits(&label, first, gap));
        if is_related && form.follows_first() && !others.is_empty() {
            close.push((hypothesis, label));
        } else if is_related || gap <= config.offer_margin {
            others.push((hypothesis, label));
        }
    }
    let rest = others.split_off(others.len().min(1));
    others.into_iter().chain(close).chain(rest).collect()
}

fn now_at(analysis: &Analysis, slices: &[Slice], at: usize, config: &EvalConfig) -> Option<Label> {
    let heard = Heard::at(analysis, slices, at, config.offer_lag);
    heard.reading_at(heard.latest_beam()?.first()?, at)
}

/// Returns the label that the hypothesis `hypothesis` gives the slice `at`.
pub fn reading_at(analysis: &Analysis, hypothesis: KeyHypothesisId, at: usize) -> Option<Label> {
    segment_at(analysis, hypothesis, at).map(|segment| segment.label())
}
