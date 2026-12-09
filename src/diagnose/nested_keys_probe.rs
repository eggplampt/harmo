//! Bounds the offers that keys nested inside keys could gain where two experts' keys differ:
//! how often both experts' keys would be offered if the reading ranked first at the end also offered its rewrites
//! (see `nested_keys`), against how often both are offered now.

use super::area_evidence::corpus;
use super::disagreement_class::{DisagreementClass, classify_disagreement};
use super::nested_keys::{RewrittenKeys, SCOPES, rewritten_keys};
use crate::bench::layer_frames::layer_frames;
use crate::bench::oracle;
use crate::bench::runner::{BenchPiece, EvalConfig, top_frames};
use crate::engine::ruleset::RuleSet;
use crate::engine::search::analyze;
use crate::theory::key::Key;
use crate::theory::label::Label;
use rayon::prelude::*;
use std::collections::BTreeMap;

const KEYS_AGREE: &str = "(keys agree)";

/// Counts over the frames of one group, each pair of experts counted once.
#[derive(Clone, Debug, Default)]
pub struct NestedTally {
    pub frames: u64,
    /// Both experts' keys are among the keys offered by layer.
    pub offered_now: u64,
    /// The first-ranked reading's key is one of the experts' keys.
    pub final_either: u64,
    /// For each scope, both are among the first-ranked reading's key and its rewrites.
    pub final_with_rewrites: [u64; 3],
    /// For each scope, both are among the keys offered by layer and the first-ranked reading's rewrites.
    pub offered_with_rewrites: [u64; 3],
    /// For each scope, the rewritten keys not already offered, summed over the frames.
    pub keys_added: [u64; 3],
}

impl NestedTally {
    fn merge(&mut self, other: &NestedTally) {
        self.frames += other.frames;
        self.offered_now += other.offered_now;
        self.final_either += other.final_either;
        for scope in 0..SCOPES.len() {
            self.final_with_rewrites[scope] += other.final_with_rewrites[scope];
            self.offered_with_rewrites[scope] += other.offered_with_rewrites[scope];
            self.keys_added[scope] += other.keys_added[scope];
        }
    }
}

/// Tallies keyed by corpus, then by class of disagreement.
pub type NestedTallies = BTreeMap<(String, String), NestedTally>;

pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> NestedTallies {
    let per_piece: Vec<NestedTallies> =
        pieces.par_iter().filter(|p| p.analyses.len() > 1).map(|p| probe_piece(p, rules, config)).collect();
    let mut all = NestedTallies::new();
    for tallies in &per_piece {
        for (group, tally) in tallies {
            all.entry(group.clone()).or_default().merge(tally);
        }
    }
    all
}

fn probe_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> NestedTallies {
    oracle::install(piece);
    let analysis = analyze(&piece.slices, rules, &config.engine);
    let top = top_frames(&analysis, piece);
    let offered: Vec<Vec<Key>> =
        layer_frames(&analysis, piece, top.len(), config).into_iter().map(|o| o.keys).collect();
    let rewrites = rewritten_keys(&top);
    let (corpus, count) = (corpus(&piece.sets), piece.analyses.len());
    let mut tallies = NestedTallies::new();
    for (i, j) in (0..count).flat_map(|i| (i + 1..count).map(move |j| (i, j))) {
        let (first, second) = (&piece.analyses[i].1, &piece.analyses[j].1);
        for frame in 0..top.len() {
            let (Some(a), Some(b)) = (first[frame], second[frame]) else { continue };
            let tally = tallies.entry((corpus.clone(), class_name(&a, &b))).or_default();
            let frame_keys =
                FrameKeys { top: top[frame], offered: &offered[frame], rewrites: &rewrites, frame };
            frame_keys.add_to(tally, [a.key, b.key]);
        }
    }
    tallies
}

/// The class of a key disagreement: the two key classes of `diagnose`, or any other.
/// Frames where the keys agree are kept apart, so that rewrites can be counted over every frame.
fn class_name(a: &Label, b: &Label) -> String {
    if a.key == b.key {
        return KEYS_AGREE.to_string();
    }
    match classify_disagreement(a, b) {
        class @ (DisagreementClass::TonicizationVsModulation | DisagreementClass::DifferentKeySameChord) => {
            class.name().to_string()
        }
        _ => "other, keys differ".to_string(),
    }
}

/// The keys of one frame: the first-ranked reading's, those offered by layer, and the rewrites.
struct FrameKeys<'a> {
    top: Option<Label>,
    offered: &'a [Key],
    rewrites: &'a RewrittenKeys,
    frame: usize,
}

impl FrameKeys<'_> {
    fn add_to(&self, tally: &mut NestedTally, experts: [Key; 2]) {
        let covers = |keys: &dyn Fn(Key) -> bool| experts.iter().all(|&k| keys(k));
        tally.frames += 1;
        tally.offered_now += covers(&|k| self.offered.contains(&k)) as u64;
        tally.final_either += self.top.is_some_and(|t| experts.contains(&t.key)) as u64;
        for (scope, rewrites) in self.rewrites.iter().enumerate() {
            let rewrites = &rewrites[self.frame];
            let in_final = |k: Key| self.top.is_some_and(|t| t.key == k) || rewrites.contains(&k);
            tally.final_with_rewrites[scope] += covers(&in_final) as u64;
            tally.offered_with_rewrites[scope] +=
                covers(&|k| self.offered.contains(&k) || rewrites.contains(&k)) as u64;
            tally.keys_added[scope] += rewrites.iter().filter(|k| !self.offered.contains(k)).count() as u64;
        }
    }
}

/// Prints the tallies by class, all corpora together, then by corpus.
/// The keys added over every labeled frame give the change in the mean number of keys offered.
pub fn print(tallies: &NestedTallies) {
    let mut by_class: BTreeMap<String, NestedTally> = BTreeMap::new();
    let mut by_corpus: BTreeMap<String, NestedTally> = BTreeMap::new();
    let (mut differ, mut every) = (NestedTally::default(), NestedTally::default());
    for ((corpus, class), tally) in tallies {
        by_class.entry(class.clone()).or_default().merge(tally);
        every.merge(tally);
        if class != KEYS_AGREE {
            by_corpus.entry(corpus.clone()).or_default().merge(tally);
            differ.merge(tally);
        }
    }
    print_header();
    for (class, tally) in &by_class {
        print_row(class, tally);
    }
    print_row("all where keys differ", &differ);
    print_row("every labeled frame", &every);
    for (corpus, tally) in &by_corpus {
        print_row(&format!("corpus {corpus}"), tally);
    }
    for ((corpus, class), tally) in tallies.iter().filter(|((_, class), _)| class != KEYS_AGREE) {
        print_row(&format!("{corpus}: {class}"), tally);
    }
}

fn print_header() {
    let scopes = |prefix: &str| SCOPES.map(|s| format!("{prefix} ({s})")).join(" | ");
    println!(
        "| group | frames | first-ranked has either key | both offered now | {} | {} | {} |",
        scopes("first-ranked + rewrites"),
        scopes("offered + rewrites"),
        scopes("keys added per frame")
    );
}

fn print_row(name: &str, tally: &NestedTally) {
    let share = |count: u64| 100.0 * count as f64 / tally.frames.max(1) as f64;
    let per_frame = |count: u64| count as f64 / tally.frames.max(1) as f64;
    let cells = |values: [u64; 3], format: &dyn Fn(u64) -> String| values.map(format).join(" | ");
    println!(
        "| {name} | {} | {:.1} | {:.1} | {} | {} | {} |",
        tally.frames,
        share(tally.final_either),
        share(tally.offered_now),
        cells(tally.final_with_rewrites, &|c| format!("{:.1}", share(c))),
        cells(tally.offered_with_rewrites, &|c| format!("{:.1}", share(c))),
        cells(tally.keys_added, &|c| format!("{:.2}", per_frame(c))),
    );
}
