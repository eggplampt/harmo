//! Round 30 probe: how many frames re-reading the figure beat by beat inside the first-ranked reading's harmonies
//! would turn right and wrong against the main expert, and how often the re-read figure and the first-ranked reading's
//! together hold both experts' chords where they differ in inversion or seventh only.
//! Not part of the benchmark.

use super::equivalence_detail::JudgedReading;
use super::frames::frame_slices;
use super::layer_frames::layer_frames;
use super::layer_offers::{ChordName, LayerOffers};
use super::metrics::is_exact_match;
use super::probe_figures_class::{FigureClass, figure_classes};
use super::probe_figures_reading::{FigureVariant, read_figures};
use super::runner::{BenchPiece, EvalConfig, now_frames, top_frames};
use crate::diagnose::disagreement_class::{DisagreementClass, classify_disagreement};
use crate::engine::ruleset::RuleSet;
use crate::engine::search::analyze;
use crate::pitch::pitch_class;
use crate::score::slicing::Slice;
use crate::theory::label::Label;
use rayon::prelude::*;
use serde::Serialize;
use std::collections::BTreeMap;

/// Frames of one group, scored before and after the figure is re-read.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Tally {
    pub frames: u64,
    pub full_gained: u64,
    pub full_lost: u64,
    pub eq_gained: u64,
    pub eq_lost: u64,
}

/// Frames where two experts differ in one class, and how often both their chords are held.
#[derive(Clone, Debug, Default, Serialize)]
pub struct OfferTally {
    pub frames: u64,
    /// The first-ranked reading's chord (root, quality and inversion) matches one expert's.
    pub final_matches_either: u64,
    /// The re-read chord matches one expert's.
    pub read_matches_either: u64,
    /// Each expert's chord is the first-ranked reading's or the re-read one.
    pub both_chords: u64,
    /// Each expert's whole label is the first-ranked reading's or the re-read one.
    pub both_full: u64,
    /// Each expert's chord is among the chords the engine offers by layer at the time.
    pub both_offered: u64,
    /// Each expert's chord is among those chords or is the re-read one.
    pub both_offered_or_read: u64,
    /// The chords offered by layer, summed over the frames.
    pub offered: u64,
    /// The chords offered by layer with the re-read one added where it is not among them, summed over the frames.
    pub offered_or_read: u64,
    /// Each expert's chord is among the chords offered by layer or is the figure re-read
    /// inside the harmony of the reading at the time.
    pub both_offered_or_now: u64,
    /// The chords offered by layer with that figure added where it is not among them, summed over the frames.
    pub offered_or_now: u64,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct FigureCounts {
    /// Tallies keyed by a grouping ("all", "class", "corpus", "change") and a group within it.
    pub tallies: BTreeMap<(String, String), Tally>,
    /// Offer tallies keyed by the class of the experts' disagreement.
    pub offers: BTreeMap<String, OfferTally>,
}

pub fn probe(
    pieces: &[BenchPiece],
    rules: &RuleSet,
    config: &EvalConfig,
    variant: FigureVariant,
) -> FigureCounts {
    let counted = pieces.par_iter().map(|piece| probe_piece(piece, rules, config, variant));
    counted.reduce(FigureCounts::default, merge)
}

fn probe_piece(
    piece: &BenchPiece,
    rules: &RuleSet,
    config: &EvalConfig,
    variant: FigureVariant,
) -> FigureCounts {
    let analysis = analyze(&piece.slices, rules, &config.engine);
    let top = top_frames(&analysis, piece);
    let read = read_figures(&piece.slices, &piece.measures, &top, variant);
    let mut counts = FigureCounts::default();
    tally_accuracy(&mut counts, piece, config, (&top, &read));
    if piece.analyses.len() > 1 {
        let offers = layer_frames(&analysis, piece, top.len(), config);
        let now = now_frames(&analysis, piece, top.len(), config);
        let now_read = read_figures(&piece.slices, &piece.measures, &now, variant);
        tally_offers(&mut counts, piece, (&top, &read), (&offers, &now_read));
    }
    counts
}

fn tally_accuracy(counts: &mut FigureCounts, piece: &BenchPiece, config: &EvalConfig, (top, read): Readings) {
    let expert = &piece.analyses[0].1;
    let view = piece.expert_view(0, config.judging());
    let (top_judged, read_judged) = (JudgedReading::new(top), JudgedReading::new(read));
    let classes = figure_classes(expert, top);
    let corpus = corpus_of(piece);
    let slice_of = frame_slices(&piece.slices, expert.len());
    for (frame, truth) in expert.iter().enumerate() {
        let (Some(truth), Some(before), Some(after)) = (truth, top[frame], read[frame]) else {
            continue;
        };
        let full = (is_exact_match(&before, truth), is_exact_match(&after, truth));
        let eq =
            (view.credit_in(&top_judged, frame).is_some(), view.credit_in(&read_judged, frame).is_some());
        let class = classes[frame].map_or("unlabelled", FigureClass::name);
        let old_bass = old_bass_at(&piece.slices[slice_of[frame]], (&before, &after));
        let groups = [
            ("all", "all"),
            ("class", class),
            ("corpus", corpus.as_str()),
            ("change", change_of(&before, &after)),
            ("first-ranked reading's bass where the bass moved", old_bass),
        ];
        for (grouping, group) in groups {
            let tally = counts.tallies.entry((grouping.to_string(), group.to_string())).or_default();
            add_frame(tally, full, eq);
        }
    }
}

/// Names whether the first-ranked reading's bass still sounds at a frame where the re-read figure moved the bass.
fn old_bass_at(slice: &Slice, (before, after): (&Label, &Label)) -> &'static str {
    let old = pitch_class(before.bass());
    match slice.notes.iter().position(|n| n.midi.rem_euclid(12) as u8 == old) {
        _ if before.bass() == after.bass() => "bass not moved",
        Some(0) => "sounds lowest",
        Some(_) => "sounds above the lowest note",
        None => "silent",
    }
}

type Readings<'a> = (&'a [Option<Label>], &'a [Option<Label>]);

fn add_frame(tally: &mut Tally, full: (bool, bool), eq: (bool, bool)) {
    tally.frames += 1;
    tally.full_gained += (!full.0 && full.1) as u64;
    tally.full_lost += (full.0 && !full.1) as u64;
    tally.eq_gained += (!eq.0 && eq.1) as u64;
    tally.eq_lost += (eq.0 && !eq.1) as u64;
}

/// Names what re-reading changed in a frame's label.
fn change_of(before: &Label, after: &Label) -> &'static str {
    let seventh = (before.quality.is_seventh(), after.quality.is_seventh());
    let bass = before.bass() != after.bass();
    match (seventh, bass) {
        _ if before == after => "unchanged",
        ((true, false), false) => "seventh dropped",
        ((true, false), true) => "seventh dropped, bass moved",
        ((false, true), false) => "seventh added",
        ((false, true), true) => "seventh added, bass moved",
        (_, true) => "bass moved",
        _ => "other",
    }
}

fn tally_offers(
    counts: &mut FigureCounts,
    piece: &BenchPiece,
    (top, read): Readings,
    (offers, now_read): (&[LayerOffers], &[Option<Label>]),
) {
    let second = &piece.analyses[1].1;
    for (frame, (main, other)) in piece.analyses[0].1.iter().zip(second).enumerate() {
        let (Some(main), Some(other), Some(before), Some(after)) = (main, other, top[frame], read[frame])
        else {
            continue;
        };
        let class = match classify_disagreement(main, other) {
            _ if same_chord(main, other) => continue,
            DisagreementClass::Inversion => "same chord, another inversion",
            DisagreementClass::SeventhVsTriad => "seventh against triad",
            _ => "another chord",
        };
        for class in [class, "any chord"] {
            let tally = counts.offers.entry(class.to_string()).or_default();
            add_offer_frame(tally, (main, other), (before, after, now_read[frame]), &offers[frame]);
        }
    }
}

/// Counts one frame where the experts' chords differ.
fn add_offer_frame(
    tally: &mut OfferTally,
    (main, other): (&Label, &Label),
    (before, after, now): (Label, Label, Option<Label>),
    offers: &LayerOffers,
) {
    let held =
        |expert: &Label, same: fn(&Label, &Label) -> bool| same(expert, &before) || same(expert, &after);
    tally.frames += 1;
    tally.final_matches_either += (same_chord(main, &before) || same_chord(other, &before)) as u64;
    tally.read_matches_either += (same_chord(main, &after) || same_chord(other, &after)) as u64;
    tally.both_chords += (held(main, same_chord) && held(other, same_chord)) as u64;
    tally.both_full += (held(main, is_exact_match) && held(other, is_exact_match)) as u64;
    let chords = &offers.chords;
    let offered = |expert: &Label| chords.contains(&ChordName::of(expert));
    tally.both_offered += (offered(main) && offered(other)) as u64;
    let offered_or_read = |expert: &Label| offered(expert) || same_chord(expert, &after);
    tally.both_offered_or_read += (offered_or_read(main) && offered_or_read(other)) as u64;
    tally.offered += chords.len() as u64;
    tally.offered_or_read += chords.len() as u64 + !chords.contains(&ChordName::of(&after)) as u64;
    let is_now = |expert: &Label| now.is_some_and(|n| same_chord(expert, &n));
    tally.both_offered_or_now +=
        ((offered(main) || is_now(main)) && (offered(other) || is_now(other))) as u64;
    let now_extra = now.is_some_and(|n| !chords.contains(&ChordName::of(&n)));
    tally.offered_or_now += chords.len() as u64 + now_extra as u64;
}

fn same_chord(a: &Label, b: &Label) -> bool {
    a.root == b.root && a.quality == b.quality && a.inversion == b.inversion
}

/// Returns the collection a piece belongs to: the first `tune-` subset it is in, or "other".
fn corpus_of(piece: &BenchPiece) -> String {
    let subset = piece.sets.iter().find_map(|s| s.strip_prefix("tune-"));
    subset.map_or("other".into(), str::to_string)
}

fn merge(mut all: FigureCounts, counts: FigureCounts) -> FigureCounts {
    for (key, tally) in counts.tallies {
        let sum = all.tallies.entry(key).or_default();
        sum.frames += tally.frames;
        sum.full_gained += tally.full_gained;
        sum.full_lost += tally.full_lost;
        sum.eq_gained += tally.eq_gained;
        sum.eq_lost += tally.eq_lost;
    }
    for (key, tally) in counts.offers {
        let sum = all.offers.entry(key).or_default();
        sum.frames += tally.frames;
        sum.final_matches_either += tally.final_matches_either;
        sum.read_matches_either += tally.read_matches_either;
        sum.both_chords += tally.both_chords;
        sum.both_full += tally.both_full;
        sum.both_offered += tally.both_offered;
        sum.both_offered_or_read += tally.both_offered_or_read;
        sum.offered += tally.offered;
        sum.offered_or_read += tally.offered_or_read;
        sum.both_offered_or_now += tally.both_offered_or_now;
        sum.offered_or_now += tally.offered_or_now;
    }
    all
}
