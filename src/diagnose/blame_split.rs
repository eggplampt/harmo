//! Splits the score gap between the first-ranked path and the moment's path by rule, by hook, by where the
//! scored segment lies against the stretch, by when the music each charge reads is heard, and by
//! whether the two paths read that music alike.

use crate::engine::layers::Layers;
use crate::engine::model::KeyHypothesisId;
use crate::engine::path::{SegmentReading, segments_in};
use crate::engine::ruleset::RuleSet;
use crate::engine::trace::{trace_hooks, trace_slice_hooks};
use crate::score::slicing::Slice;
use crate::theory::label::Label;
use serde::Serialize;

/// How far past the stretch's end music still counts as near, in quarter notes:
/// the lag that offered readings and look-ahead rules already allow.
pub const NEAR: f64 = 2.0;

/// One rule's share of the gap from one hook, place, time and reading, positive where it favours the first-ranked path.
#[derive(Clone, Debug, Serialize)]
pub struct Blame {
    pub rule: &'static str,
    /// `slice`, `transition`, `departure`, `close` or `bass_rival`.
    pub hook: &'static str,
    /// The scored segment: `before` (ending before the stretch), `stretch` (covering part of it) or `later`.
    pub place: &'static str,
    /// When the music the charge reads is heard: `stretch` (by the stretch's end), `near` (within
    /// `NEAR` quarter notes after it) or `far`. A slice charge is placed at its slice, a close at the
    /// segment's last slice, and the other hooks at its first.
    pub zone: &'static str,
    /// For a charge after the stretch, how the other path reads the same slice: `alike` (the same
    /// reading in a segment with the same slices), `alike, other span` (the same reading in a segment
    /// with other slices) or `differs`; `-` for a charge by the stretch's end.
    pub reading: &'static str,
    pub amount: f32,
}

/// Each slice's reading and segment span along one path, where the path reaches.
type Readings = Vec<Option<(Label, (usize, usize))>>;

/// The stretch and the two paths to compare.
pub struct Split<'a> {
    pub layers: &'a Layers,
    pub slices: &'a [Slice],
    pub rules: &'a RuleSet,
    /// The stretch's first and last slice.
    pub stretch: (usize, usize),
}

impl Split<'_> {
    /// Splits the gap between `top` and `moment`; with `closed`, each path's last segment is closed.
    pub fn split(&self, (top, moment): (KeyHypothesisId, KeyHypothesisId), closed: bool) -> Vec<Blame> {
        let paths = [top, moment].map(|h| segments_in(self.layers, self.slices, h));
        let readings = paths.each_ref().map(|path| self.readings(path));
        let shared = paths[0].iter().zip(&paths[1]).take_while(|(a, b)| a.hypothesis == b.hypothesis).count();
        let mut blames: Vec<Blame> = Vec::new();
        for (side, sign) in [(0, 1.0), (1, -1.0)] {
            let path = &paths[side];
            for (index, segment) in path.iter().enumerate().skip(shared) {
                let skip_close = !closed && index + 1 == path.len();
                for (rule, hook, at, amount) in self.charges(segment, skip_close) {
                    let (zone, reading) = (self.zone(at), relation(&readings, side, at));
                    let reading = if zone == "stretch" { "-" } else { reading };
                    let place = self.place(segment);
                    add(&mut blames, Blame { rule, hook, place, zone, reading, amount: sign * amount });
                }
            }
        }
        blames.retain(|b| b.amount.abs() >= 0.005);
        blames
    }

    fn readings(&self, path: &[SegmentReading]) -> Readings {
        let mut readings = vec![None; self.slices.len()];
        for segment in path {
            let (first, end) = segment.slices;
            readings[first..end].fill(Some((segment.label, segment.slices)));
        }
        readings
    }

    fn place(&self, segment: &SegmentReading) -> &'static str {
        let (first, end) = segment.slices;
        if end <= self.stretch.0 {
            "before"
        } else if first <= self.stretch.1 {
            "stretch"
        } else {
            "later"
        }
    }

    /// Returns each charge on a segment with its rule, hook and slice.
    fn charges(
        &self,
        segment: &SegmentReading,
        skip_close: bool,
    ) -> Vec<(&'static str, &'static str, usize, f32)> {
        let (layers, (first, end)) = (self.layers, segment.slices);
        let whole = trace_hooks(layers, (self.slices, (first, end)), self.rules, segment.hypothesis, false);
        let is_close = |hook: &str| hook.ends_with("_close");
        let mut charges: Vec<_> = whole
            .iter()
            .filter(|c| !(skip_close && is_close(c.hook)))
            .map(|c| (c.rule, hook_name(c.hook), if is_close(c.hook) { end - 1 } else { first }, c.weighted))
            .collect();
        let by_slice = trace_slice_hooks(layers, (self.slices, (first, end)), self.rules, segment.hypothesis);
        charges.extend(by_slice.into_iter().map(|(rule, at, amount)| (rule, "slice", at, amount)));
        charges
    }

    fn zone(&self, slice: usize) -> &'static str {
        let last = &self.slices[self.stretch.1];
        if slice <= self.stretch.1 {
            "stretch"
        } else if self.slices[slice].start < last.start + last.duration + NEAR - 1e-6 {
            "near"
        } else {
            "far"
        }
    }
}

/// Tells how the other path reads the slice that one path reads at `at`.
fn relation(readings: &[Readings; 2], side: usize, at: usize) -> &'static str {
    match (readings[side][at], readings[1 - side][at]) {
        (Some(own), Some(other)) if own == other => "alike",
        (Some(own), Some(other)) if own.0 == other.0 => "alike, other span",
        _ => "differs",
    }
}

fn hook_name(hook: &'static str) -> &'static str {
    hook.split_once('_').map_or(hook, |(_, kind)| kind)
}

fn add(blames: &mut Vec<Blame>, blame: Blame) {
    let key = |b: &Blame| (b.rule, b.hook, b.place, b.zone, b.reading);
    match blames.iter_mut().find(|b| key(b) == key(&blame)) {
        Some(found) => found.amount += blame.amount,
        None => blames.push(blame),
    }
}

#[cfg(test)]
#[path = "blame_split_tests.rs"]
mod tests;
