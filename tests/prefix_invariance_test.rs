//! Prefix invariance: what the analysis reports as heard or held at a moment must not change when the
//! music after the moment, beyond the offer lag, is taken away.
//!
//! For real pieces from each corpus, the engine runs on the piece and again on the piece cut off at
//! several barlines. Everything the analysis reports as heard at a moment (the reading held, the
//! cadences, phrase endings and key changes held, the cadences and phrase endings heard at the moment,
//! the readings offered, the chords offered with the figures heard at the beat, the key status and the committed key,
//! and the cadence readings the beam implies) is listed by the
//! slice whose beam it is read from. Wherever that slice ends at least the offer lag before the cut, the
//! two runs must list the same. A difference means some post-pass used music that had not been heard.
//!
//! The pieces come from `data/`, which `tools/prepare_corpus.py` writes. Without it the test does nothing.

use harmo::bench::committed_key::{KEY_BELIEFS, committed_keys};
use harmo::bench::figure_offers::FigureOffers;
use harmo::bench::layer_frames::layer_offers_at;
use harmo::bench::manifest::Manifest;
use harmo::bench::runner::{EvalConfig, lagged_slice};
use harmo::cadence::reader::cadences_now;
use harmo::engine::history::ReadingHistory;
use harmo::engine::path::segments_of;
use harmo::engine::ruleset::{RuleSet, Weights};
use harmo::engine::search::{Analysis, analyze};
use harmo::modulation::key_changes;
use harmo::output::cadence_offers::readings_in_beam;
use harmo::output::cadences::CadenceContext;
use harmo::output::cadences_held::cadences_held_by_slice;
use harmo::output::key_status::key_status_output;
use harmo::output::moments::best_hypothesis_after;
use harmo::output::offers::{OfferContext, offers_output};
use harmo::output::rank_history::HistoryContext;
use harmo::phrase::Evidence;
use harmo::phrase::held::ending_slices_held;
use harmo::phrase::melody::melody_of;
use harmo::phrase::reader::{Music, ending_slices_now};
use harmo::rules::default_rules;
use harmo::score::model::{Offset, Score};
use harmo::score::musicxml::read_score;
use harmo::score::slicing::{Slice, slice_score};
use rayon::prelude::*;
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

/// One piece from each corpus of `tune`, as the manifest names it.
const PIECES: [&str; 10] = [
    "early-choral-bach-johann-sebastian-chorales-011",
    "textbooks-aldwell-edward-harmony-and-voice-leading-2a",
    "openscore-liedercorpus-bonis-mel-allons-prier",
    "quartets-beethoven-ludwig-van-op018-no1-2",
    "piano-sonatas-mozart-wolfgang-amadeus-k279-2",
    "piano-sonatas-beethoven-ludwig-van-op002-no2-1",
    "variations-and-grounds-mozart-wolfgang-amadeus-k353",
    "quartets-haydn-franz-joseph-op20-no6-3",
    "keyboard-other-bach-johann-sebastian-the-well-tempered-clavier-i-01",
    "keyboard-other-chopin-frederic-preludes-op-28-20",
];

/// The most bars of a piece that are read, which keeps the test quick. Prefix invariance holds between
/// any two prefixes, so the longest one read stands for the whole piece.
const BARS: usize = 40;

/// The barlines at which each piece is cut, as shares of the bars read.
const CUTS: [f64; 4] = [0.3, 0.5, 0.7, 0.9];

/// The most differences listed for one cut.
const LISTED: usize = 3;

/// What the analysis reports as heard at each moment, by the slice whose beam it is read from,
/// then by what it is.
type Heard = BTreeMap<(usize, String), String>;

#[test]
fn what_is_heard_at_a_moment_does_not_depend_on_later_music() {
    let Ok(manifest) = Manifest::load(Path::new("data")) else {
        eprintln!("no data/: prefix invariance not checked");
        return;
    };
    let (pieces, bars) = pieces_checked(&manifest);
    let differences: Vec<String> =
        pieces.par_iter().flat_map(|id| piece_differences(&manifest, id, bars)).collect();
    assert!(differences.is_empty(), "heard reports depend on later music:\n{}", differences.join("\n"));
}

/// Returns the pieces to check and the most bars of each to read: those of `PIECES`, or, with the
/// environment variable `HARMO_PREFIX_SET`, every piece of that set, read to `HARMO_PREFIX_BARS` bars
/// (all of each piece when it is not given).
fn pieces_checked(manifest: &Manifest) -> (Vec<String>, usize) {
    let Ok(set) = std::env::var("HARMO_PREFIX_SET") else {
        return (PIECES.iter().map(|id| id.to_string()).collect(), BARS);
    };
    let bars = std::env::var("HARMO_PREFIX_BARS").ok().and_then(|bars| bars.parse().ok());
    (manifest.select(&[set]).iter().map(|p| p.id.clone()).collect(), bars.unwrap_or(usize::MAX))
}

/// Returns the first differences between the piece's run and each cut run, described.
fn piece_differences(manifest: &Manifest, id: &str, bars: usize) -> Vec<String> {
    let entry = manifest.pieces.iter().find(|p| p.id == id).expect("the piece is in the manifest");
    let score = read_score(&manifest.root.join(&entry.score)).expect("the score reads");
    let bars = score.measures.len().min(bars);
    let whole = cut(&score, barline(&score, bars));
    let full = heard(&whole);
    let cuts = CUTS.iter().map(|share| barline(&score, (share * bars as f64) as usize));
    cuts.flat_map(|time| {
        differences(&full, &heard(&cut(&whole, time)), time).into_iter().map(|d| format!("{id}: {d}"))
    })
    .collect()
}

/// When bar `index` begins, or the score ends.
fn barline(score: &Score, index: usize) -> Offset {
    score.measures.get(index).map_or(score.end(), |measure| measure.start)
}

/// Returns the score as heard up to `time`: notes begun by then, cut off there, and the bars begun by then.
fn cut(score: &Score, time: Offset) -> Score {
    const EPSILON: f64 = 1e-6;
    let notes = score
        .notes
        .iter()
        .filter(|note| note.onset < time - EPSILON)
        .map(|note| {
            let mut note = note.clone();
            note.duration = note.duration.min(time - note.onset);
            note
        })
        .collect();
    Score {
        notes,
        measures: score.measures.iter().filter(|m| m.start < time - EPSILON).cloned().collect(),
        fermata_ends: score.fermata_ends.iter().copied().filter(|&t| t <= time + EPSILON).collect(),
        key_signatures: score.key_signatures.iter().copied().filter(|k| k.start < time - EPSILON).collect(),
    }
}

/// Describes, for the comparable moments, each report that differs between the full run and the cut run.
fn differences(full: &Run, cut: &Run, time: Offset) -> Vec<String> {
    let lag = EvalConfig::default().offer_lag;
    let is_comparable = |slice: usize| {
        let s = &full.slices[slice];
        s.start + s.duration + lag <= time + 1e-6
    };
    let keys: std::collections::BTreeSet<&(usize, String)> =
        full.heard.keys().chain(cut.heard.keys()).filter(|(slice, _)| is_comparable(*slice)).collect();
    keys.into_iter()
        .filter(|key| full.heard.get(*key) != cut.heard.get(*key))
        .take(LISTED)
        .map(|key| {
            let missing = || "nothing".to_string();
            let (slice, kind) = key;
            let slice = *slice;
            format!(
                "cut at {time}: {kind} at the beam of slice {slice} ({:.2})\n  full: {}\n  cut:  {}",
                full.slices[slice].start,
                full.heard.get(key).cloned().unwrap_or_else(missing),
                cut.heard.get(key).cloned().unwrap_or_else(missing)
            )
        })
        .collect()
}

/// A run of the engine and what it reports as heard.
struct Run {
    slices: Vec<Slice>,
    heard: Heard,
}

fn heard(score: &Score) -> Run {
    let slices = slice_score(score);
    let rules = RuleSet::new(default_rules(), &Weights::new()).unwrap();
    let config = EvalConfig::default();
    let analysis = analyze(&slices, &rules, &config.engine);
    let mut heard = Heard::new();
    let run = Context { score, slices: &slices, analysis: &analysis, rules: &rules, config: &config };
    held(&run, &mut heard);
    offered(&run, &mut heard);
    figure_offers(&run, &mut heard);
    committed(&run, &mut heard);
    heard_now(&run, &mut heard);
    Run { slices, heard }
}

struct Context<'a> {
    score: &'a Score,
    slices: &'a [Slice],
    analysis: &'a Analysis,
    rules: &'a RuleSet,
    config: &'a EvalConfig,
}

/// The reading held after each slice, with its cadences, phrase endings and key changes.
fn held(run: &Context, heard: &mut Heard) {
    let (analysis, slices) = (run.analysis, run.slices);
    let context = CadenceContext { score: run.score, slices, analysis, config: run.config };
    let cadences = cadences_held_by_slice(&context);
    let melody = melody_of(run.score);
    let music = Music { slices, melody: &melody };
    let endings = ending_slices_held(&music, &cadences, Evidence::ALL);
    for at in 0..slices.len() {
        let segments =
            best_hypothesis_after(analysis, slices, at).map_or(vec![], |h| segments_of(analysis, slices, h));
        let readings: Vec<String> = segments
            .iter()
            .map(|s| {
                format!(
                    "{}-{} {}: {} {:?}",
                    s.start,
                    s.end,
                    s.label.key.name(),
                    s.label.figure(),
                    s.reading.function.category
                )
            })
            .collect();
        let labels: Vec<_> = segments.iter().map(|s| s.label).collect();
        heard.insert((at, "held reading".into()), readings.join(", "));
        heard.insert((at, "held cadences".into()), format!("{:?}", cadences[at]));
        heard.insert((at, "held phrase endings".into()), format!("{:?}", endings[at]));
        heard.insert((at, "held key changes".into()), format!("{:?}", key_changes(&labels)));
    }
}

/// The readings offered for each slice, its key status, and the cadence readings that the beam implies
/// for it, each read from the beam the offer lag after the slice.
fn offered(run: &Context, heard: &mut Heard) {
    let no_histories: [ReadingHistory; 0] = [];
    for at in 0..run.slices.len() {
        let beam = lagged_slice(run.slices, at, run.config.offer_lag);
        let history = HistoryContext { at, score: run.score, slices: run.slices, analysis: run.analysis };
        let context = OfferContext {
            history: &history,
            histories: &no_histories,
            rules: run.rules,
            config: run.config,
        };
        let offers = without_rank_histories(serde_json::to_value(offers_output(&context)).unwrap());
        heard.insert((beam, slice_kind("offers", at)), offers.to_string());
        let status = serde_json::to_value(key_status_output(&context)).unwrap();
        heard.insert((beam, slice_kind("key status", at)), status.to_string());
        let cadences = readings_in_beam(run.analysis, run.slices, run.config, at);
        heard.insert((beam, slice_kind("cadence readings in the beam", at)), format!("{cadences:?}"));
    }
}

/// The chords offered by layer for each slice with the figures heard at its beat added,
/// read from the beam the offer lag after the slice.
fn figure_offers(run: &Context, heard: &mut Heard) {
    let config = EvalConfig { figure_offers: FigureOffers::TwoHarmonies, ..run.config.clone() };
    for at in 0..run.slices.len() {
        let beam = lagged_slice(run.slices, at, config.offer_lag);
        let chords = layer_offers_at(run.analysis, run.slices, at, &config).chords;
        heard.insert((beam, slice_kind("chords offered with beat figures", at)), format!("{chords:?}"));
    }
}

/// The committed key at the time of each slice under each belief, read from the beam the offer lag after it.
fn committed(run: &Context, heard: &mut Heard) {
    let margins = (run.config.offer_lag, run.config.interpretive_margin);
    for belief in KEY_BELIEFS {
        for (at, held) in committed_keys(run.analysis, run.slices, margins, belief).iter().enumerate() {
            let beam = lagged_slice(run.slices, at, run.config.offer_lag);
            let kind = slice_kind(&format!("committed key ({})", belief.name()), at);
            heard.insert((beam, kind), format!("{:?}", held.map(|h| (h.key, h.belief))));
        }
    }
}

/// The cadences and phrase endings heard at the moment, each by the slice whose beam hears it.
fn heard_now(run: &Context, heard: &mut Heard) {
    let lag = run.config.offer_lag;
    let cadences = cadences_now(run.analysis, run.slices, lag);
    for cadence in &cadences {
        let entry = heard
            .entry((lagged_slice(run.slices, cadence.slice, lag), "cadence heard now".into()))
            .or_default();
        entry.push_str(&format!("{cadence:?} "));
    }
    let melody = melody_of(run.score);
    let music = Music { slices: run.slices, melody: &melody };
    for (ending, time) in ending_slices_now(&music, &cadences, Evidence::ALL) {
        let moment = slice_ending_by(run.slices, time);
        heard.entry((moment, "phrase ending heard now".into())).or_default().push_str(&format!("{ending} "));
    }
    for at in 0..run.slices.len() {
        heard.entry((at, "cadence heard now".into())).or_default();
        heard.entry((at, "phrase ending heard now".into())).or_default();
    }
}

/// Returns the first slice that ends at or after `time`, or the last slice.
fn slice_ending_by(slices: &[Slice], time: f64) -> usize {
    let before = slices.partition_point(|s| s.start + s.duration < time - 1e-6);
    before.min(slices.len() - 1)
}

/// Names a report about slice `at` read from a later beam.
fn slice_kind(kind: &str, at: usize) -> String {
    format!("{kind} of slice {at}")
}

/// Removes the rank histories, which follow a reading through later beams by design.
fn without_rank_histories(mut value: Value) -> Value {
    match &mut value {
        Value::Object(map) => {
            map.remove("rank_history");
            for item in map.values_mut() {
                *item = without_rank_histories(item.take());
            }
        }
        Value::Array(items) => {
            for item in items.iter_mut() {
                *item = without_rank_histories(item.take());
            }
        }
        _ => {}
    }
    value
}
