//! Round 14 probe: whether missed and false chords look like embellishing chords, such as passing
//! and neighbour chords within a prolonged harmony (Kostka, Payne and Almén 2023, pp. 106, 118–119, 137;
//! Burstein and Straus, ch. 24), more often than each other or than chords both readings change at.
//! Every feature uses music heard at most two quarter notes after the chord's onset. Not part of the benchmark.

use super::frames::{FRAME, frame_slices};
use super::probe_succession_score::{ChordEvent, LOOKAHEAD, chord_events, has_same_root};
use super::probe_succession_sites::{SiteKind, find_sites, shared_changes};
use super::probe_syntax_roles::role_of;
use super::runner::{BenchPiece, EvalConfig, top_frames};
use crate::engine::ruleset::RuleSet;
use crate::engine::search::analyze;
use crate::score::meter::metric_level;
use crate::score::slicing::measure_at;
use crate::theory::label::Label;
use rayon::prelude::*;

/// Missed chords (the analyst's), false chords (the first-ranked reading's), and chords both change to.
pub const GROUPS: [&str; 3] = ["missed", "false", "shared"];

/// One chord change and what surrounds it, in the reading that has the change.
#[derive(Clone, Copy, Debug)]
pub struct Profile {
    pub group: usize,
    pub frames: usize,
    pub level: u8,
    /// The bass enters by step, leaves by step or back to the bass before, the onset is below the beat,
    /// and the same chord or the same function stands on both sides.
    pub features: [bool; 4],
}

/// Profiles every key-right missed and false chord and every shared change of root.
pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<Profile> {
    pieces.par_iter().flat_map(|p| probe_piece(p, rules, config)).collect()
}

fn probe_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> Vec<Profile> {
    let top = top_frames(&analyze(&piece.slices, rules, &config.engine), piece);
    let expert = &piece.analyses[0].1;
    let context = Context::new(piece, [expert, &top]);
    let differing = find_sites(expert, &top).into_iter().filter(|s| s.key_right);
    let mut changes: Vec<(usize, usize, usize)> = differing
        .filter_map(|s| match s.kind {
            SiteKind::Missed => Some((0, s.onset, s.end)),
            SiteKind::False => Some((1, s.onset, s.end)),
            SiteKind::Different => None,
        })
        .collect();
    changes.extend(shared_changes(expert, &top).into_iter().map(|(s, end)| (2, s, end)));
    changes.into_iter().filter_map(|c| context.profile(c)).collect()
}

struct Context<'a> {
    piece: &'a BenchPiece,
    readings: [&'a [Option<Label>]; 2],
    events: [Vec<ChordEvent>; 2],
    basses: Vec<Option<i32>>,
}

impl<'a> Context<'a> {
    fn new(piece: &'a BenchPiece, readings: [&'a [Option<Label>]; 2]) -> Self {
        let slices = frame_slices(&piece.slices, readings[0].len());
        let bass = |&s: &usize| piece.slices.get(s).and_then(|s| s.bass()).map(|n| n.midi);
        let basses = slices.iter().map(bass).collect();
        Context { piece, readings, events: readings.map(chord_events), basses }
    }

    fn profile(&self, (group, onset, end): (usize, usize, usize)) -> Option<Profile> {
        let events = &self.events[if group == 1 { 1 } else { 0 }];
        let index = events.iter().position(|e| e.onset == onset).filter(|&i| i > 0)?;
        let (prev, chord) = (&events[index - 1], &events[index]);
        let next = events.get(index + 1).filter(|n| n.onset <= onset + LOOKAHEAD);
        let (before, here) = (self.bass_before(onset)?, self.basses[onset]?);
        let after = next.and_then(|n| self.basses[n.onset]);
        let features = [
            is_step(before, here),
            after.is_some_and(|a| is_step(here, a) || a == before),
            self.level(onset) < 2,
            next.is_some_and(|n| is_same_side(prev, n, chord)),
        ];
        Some(Profile { group, frames: self.frames(group, onset, end), level: self.level(onset), features })
    }

    fn bass_before(&self, onset: usize) -> Option<i32> {
        self.basses[..onset].iter().rev().find_map(|b| *b)
    }

    fn level(&self, frame: usize) -> u8 {
        let (measures, time) = (&self.piece.measures, frame as f64 * FRAME);
        measures.get(measure_at(measures, time)).map_or(0, |m| metric_level(m, time - m.start))
    }

    /// The frames of the change where the two readings' roots differ, or agree for a shared change.
    fn frames(&self, group: usize, onset: usize, end: usize) -> usize {
        let [expert, top] = self.readings;
        let matches = |f: usize| match (expert[f], top[f]) {
            (Some(a), Some(b)) => has_same_root(&a, &b) == (group == 2),
            _ => false,
        };
        (onset..end.min(expert.len())).filter(|&f| matches(f)).count()
    }
}

fn is_step(from: i32, to: i32) -> bool {
    (1..=2).contains(&from.abs_diff(to))
}

/// Whether the chords before and after are the same chord, or have the same function
/// (tonic, dominant or pre-dominant) in the same key.
fn is_same_side(prev: &ChordEvent, next: &ChordEvent, chord: &ChordEvent) -> bool {
    let (a, b) = (prev.label, next.label);
    if a.key != b.key {
        return false;
    }
    let level = |l: &Label, after: Option<&Label>| role_of(l, after).level().filter(|&v| v <= 2);
    has_same_root(&a, &b) || level(&a, Some(&chord.label)).is_some_and(|v| Some(v) == level(&b, None))
}
