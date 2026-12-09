//! Probe for round 14: whether a score of chord succession favours the analyst's chords where the
//! first-ranked reading misses them more often than it favours the first-ranked reading's chords where the analyst
//! has none. Not part of the benchmark.
//!
//! At each site where the two readings differ about a change of root, each reading's moves heard from
//! a sixteenth before the change until the next change of the reading with the extra chord,
//! or two quarter notes, whichever comes first, are scored and summed (see `probe_succession_score`).

use super::probe_succession_score::{LOOKAHEAD, Scoring, chord_events, has_same_root, move_scores};
use super::probe_succession_sites::{NEAR, Site, SiteKind, changes_near, find_sites, root_changes};
use super::runner::{BenchPiece, EvalConfig, top_frames};
use crate::engine::ruleset::RuleSet;
use crate::engine::search::analyze;
use crate::theory::label::Label;
use rayon::prelude::*;

pub const KINDS: [SiteKind; 3] = [SiteKind::Missed, SiteKind::False, SiteKind::Different];
pub const SCORINGS: [Scoring; 3] = [Scoring::Chart, Scoring::Retrogression, Scoring::RootMotion];

/// One site as the probe scores it.
#[derive(Clone, Copy, Debug)]
pub struct ScoredSite {
    pub site: Site,
    /// The frames of the site where the two readings' roots differ.
    pub frames: usize,
    /// The summed scores of the analyst's and the first-ranked reading's moves, by scoring.
    pub sums: [(i32, i32); 3],
    /// The score of the move into the extra chord itself, by scoring, for missed and false chords.
    pub own: [Option<i32>; 3],
}

/// Scores every site of every piece. With `agreed`, only sites where the second analyst reads
/// the onset and the change as the main analyst does are kept, and only frames they agree on count.
pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig, agreed: bool) -> Vec<ScoredSite> {
    pieces.par_iter().flat_map(|p| probe_piece(p, rules, config, agreed)).collect()
}

fn probe_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig, agreed: bool) -> Vec<ScoredSite> {
    let top = top_frames(&analyze(&piece.slices, rules, &config.engine), piece);
    let expert = &piece.analyses[0].1;
    let second = agreed.then(|| piece.analyses.get(1).map(|a| a.1.as_slice())).flatten();
    if agreed && second.is_none() {
        return Vec::new();
    }
    let readings = Readings::new(expert, &top, second);
    let sites = find_sites(expert, &top).into_iter().filter(|s| readings.is_agreed(s));
    sites.map(|s| readings.score(s)).collect()
}

struct Readings<'a> {
    expert: &'a [Option<Label>],
    top: &'a [Option<Label>],
    second: Option<(&'a [Option<Label>], Vec<usize>)>,
    events: [Vec<super::probe_succession_score::ChordEvent>; 2],
    scores: [[Vec<i32>; 3]; 2],
}

impl<'a> Readings<'a> {
    fn new(
        expert: &'a [Option<Label>],
        top: &'a [Option<Label>],
        second: Option<&'a [Option<Label>]>,
    ) -> Self {
        let events = [chord_events(expert), chord_events(top)];
        let scores = [0, 1].map(|r| SCORINGS.map(|s| move_scores(&events[r], s)));
        let second = second.map(|labels| (labels, root_changes(labels)));
        Readings { expert, top, second, events, scores }
    }

    fn is_agreed(&self, site: &Site) -> bool {
        let Some((labels, changes)) = &self.second else { return true };
        let agrees = self.second_agrees(labels, site.onset);
        agrees && changes_near(changes, site.onset) == (site.kind != SiteKind::False)
    }

    fn second_agrees(&self, second: &[Option<Label>], frame: usize) -> bool {
        match (self.expert.get(frame).copied().flatten(), second.get(frame).copied().flatten()) {
            (Some(a), Some(b)) => a.key == b.key && has_same_root(&a, &b),
            _ => false,
        }
    }

    fn score(&self, site: Site) -> ScoredSite {
        let window = window(&site);
        let sum = |r: usize, s: usize| self.window_sum(r, s, window);
        let extra = match site.kind {
            SiteKind::Missed => Some(0),
            SiteKind::False => Some(1),
            SiteKind::Different => None,
        };
        let own = [0, 1, 2].map(|s| extra.and_then(|r| self.own_move(r, s, site.onset)));
        ScoredSite { site, frames: self.frames(&site), sums: [0, 1, 2].map(|s| (sum(0, s), sum(1, s))), own }
    }

    fn window_sum(&self, reading: usize, scoring: usize, (lo, hi): (usize, usize)) -> i32 {
        let events = &self.events[reading];
        let inside = (0..events.len()).filter(|&i| (lo..=hi).contains(&events[i].onset));
        inside.map(|i| self.scores[reading][scoring][i]).sum()
    }

    fn own_move(&self, reading: usize, scoring: usize, onset: usize) -> Option<i32> {
        let index = self.events[reading].iter().position(|e| e.onset == onset)?;
        Some(self.scores[reading][scoring][index])
    }

    fn frames(&self, site: &Site) -> usize {
        let end = site.end.min(self.expert.len());
        (site.onset..end).filter(|&f| self.differs(f)).count()
    }

    fn differs(&self, frame: usize) -> bool {
        let (Some(truth), Some(engine)) = (self.expert[frame], self.top[frame]) else { return false };
        let agreed = self.second.as_ref().is_none_or(|(labels, _)| self.second_agrees(labels, frame));
        agreed && !has_same_root(&truth, &engine)
    }
}

/// The frames whose moves count at a site: from a sixteenth before its change to the next change
/// of the reading with the extra chord, or a sixteenth after it, but no more than two quarter notes on.
fn window(site: &Site) -> (usize, usize) {
    let hi = if site.end <= site.onset + LOOKAHEAD { site.end + NEAR } else { site.onset + LOOKAHEAD };
    (site.onset.saturating_sub(NEAR), hi)
}
