//! Moment causality: the rules that shape what is offered for a moment may read the notes only up to the moment.
//!
//! The readings offered for a moment come from the hypotheses held some time after it: the offer lag at the time,
//! and two bars on once settled, as `bench` judges them. Those hypotheses may have revised their hearing of the
//! moment in the light of the music heard since, as a listener does. The rules that add to or leave out of what
//! they offer may not: a note that has yet to sound at the moment is no evidence for how the moment can be heard.
//! The prefix-invariance test cannot see this, since the music between the moment and the beam the offers are read
//! from is present in both of the runs it compares.
//!
//! For real pieces from each corpus, the engine runs once. For each slice, the readings offered (whole and by
//! layer, at the offer lag and once settled) are read twice from the same hypotheses: once from the music as it
//! is, and once with every note after the slice taken away. The two must be the same.
//!
//! The pieces come from `data/`, which `tools/prepare_corpus.py` writes. Without it the test does nothing.

use harmo::bench::layer_frames::layer_offers_heard;
use harmo::bench::manifest::Manifest;
use harmo::bench::offer_pool::OfferPool;
use harmo::bench::runner::{EvalConfig, offered_from};
use harmo::engine::ruleset::{RuleSet, Weights};
use harmo::engine::search::{Analysis, analyze};
use harmo::heard::Heard;
use harmo::rules::default_rules;
use harmo::score::musicxml::read_score;
use harmo::score::slicing::{Slice, slice_score};
use rayon::prelude::*;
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

/// The most bars of a piece that are read, which keeps the test quick.
const BARS: usize = 40;

/// The most differences listed for one piece.
const LISTED: usize = 3;

#[test]
fn what_is_offered_for_a_moment_does_not_read_later_notes() {
    let Ok(manifest) = Manifest::load(Path::new("data")) else {
        eprintln!("no data/: moment causality not checked");
        return;
    };
    let differences: Vec<String> =
        PIECES.par_iter().flat_map(|id| piece_differences(&manifest, id)).collect();
    assert!(differences.is_empty(), "offers read notes after the moment:\n{}", differences.join("\n"));
}

/// Returns the first slices of the piece whose offers change when the notes after them are taken away.
fn piece_differences(manifest: &Manifest, id: &str) -> Vec<String> {
    let entry = manifest.pieces.iter().find(|p| p.id == id).expect("the piece is in the manifest");
    let score = read_score(&manifest.root.join(&entry.score)).expect("the score reads");
    let end = score.measures.get(BARS).map_or(score.end(), |measure| measure.start);
    let slices = slice_score(&score.heard_until(end));
    let rules = RuleSet::new(default_rules(), &Weights::new()).unwrap();
    let config = EvalConfig::default();
    let analysis = analyze(&slices, &rules, &config.engine);
    let configs = [("at the time", config.clone()), ("settled", config.settled())];
    let mut found = vec![];
    for at in 0..slices.len() {
        let blind = without_notes_after(&slices, at);
        for (when, config) in &configs {
            let seen = offers(&analysis, &slices, at, config);
            let blinded = offers(&analysis, &blind, at, config);
            for ((what, with), (_, without)) in seen.iter().zip(&blinded).filter(|(a, b)| a != b) {
                found.push(format!(
                    "{id}: slice {at} ({:.2}), {what} {when}\n  with later notes:    {with}\n  without later notes: {without}",
                    slices[at].start
                ));
            }
        }
    }
    found.truncate(LISTED);
    found
}

/// Returns the slices with the notes of every slice after `at` taken away.
fn without_notes_after(slices: &[Slice], at: usize) -> Vec<Slice> {
    let blind = |(index, slice): (usize, &Slice)| {
        let notes = if index > at { vec![] } else { slice.notes.clone() };
        Slice { notes, ..slice.clone() }
    };
    slices.iter().enumerate().map(blind).collect()
}

/// Describes the readings offered for slice `at`, whole, and keys, chords and numerals by layer, from the beam the
/// configuration's offer lag after it.
fn offers(
    analysis: &Analysis,
    slices: &[Slice],
    at: usize,
    config: &EvalConfig,
) -> [(&'static str, String); 4] {
    let heard = Heard::at(analysis, slices, at, config.offer_lag);
    let whole = OfferPool::heard(&heard).map(|pool| offered_from(&heard, &pool, config));
    let layers = layer_offers_heard(&heard, config);
    [
        ("readings offered whole", format!("{whole:?}")),
        ("keys offered by layer", format!("{:?}", layers.keys)),
        ("chords offered by layer", format!("{:?}", layers.chords)),
        ("numerals offered by layer", format!("{:?}", layers.numerals)),
    ]
}
