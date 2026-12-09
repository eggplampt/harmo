//! Writes what splicing the analyst's chord into the reading ranked first at the end found (see `splice_probe`),
//! for each set and split, as plain text.

use super::missed_chord_tally::LENGTH_BANDS;
use super::splice_probe::{Outcome, SpliceRecord};
use super::splice_search::Fate;
use crate::bench::quantiles::quantiles;
use crate::engine::rule::Layer;
use crate::engine::ruleset::RuleSet;
use std::collections::BTreeMap;
use std::fmt::Write;

const LENGTH_NAMES: [&str; 4] = ["up to an 8th", "up to a quarter", "up to a half", "longer"];
const LEVEL_NAMES: [&str; 5] =
    ["0 (below subdivision)", "1 (subdivision)", "2 (beat)", "3 (half bar)", "4 (downbeat)"];

/// A named split of the missed chords and the test that keeps its chords.
type Split = (String, Box<dyn Fn(&SpliceRecord) -> bool>);

/// Chords and frames counted together.
#[derive(Clone, Copy, Default)]
struct Count {
    chords: u64,
    frames: u64,
}

impl Count {
    fn add(&mut self, record: &SpliceRecord) {
        self.chords += 1;
        self.frames += record.frames as u64;
    }
}

/// What one split of the missed chords found.
#[derive(Default)]
struct Group {
    all: Count,
    unreadable: Count,
    no_slice: Count,
    /// The spliced path scores higher: the search lost it.
    search: Count,
    /// The reading ranked first at the end scores higher or equal: the rules prefer it.
    scoring: Count,
    deltas: Vec<f64>,
    /// Fates of the analyst's chord where the spliced path scores higher, in chords.
    held_left: Count,
    held_stuck: Count,
    held_gaps: Vec<f64>,
    width: Count,
    width_after: Vec<f64>,
    width_gaps: Vec<f64>,
    chord_limit: Count,
    chord_limit_after: Vec<f64>,
    chord_limit_gaps: Vec<f64>,
    cut: Count,
    never: Count,
    never_proposed: Count,
    never_opened_later: Count,
    /// Each rule's summed share where the reading ranked first at the end scores higher.
    shares: BTreeMap<&'static str, f64>,
}

impl Group {
    fn add(&mut self, record: &SpliceRecord) {
        self.all.add(record);
        let Outcome::Scored { delta, shares, fate, .. } = &record.outcome else {
            let count = if matches!(record.outcome, Outcome::Unreadable) {
                &mut self.unreadable
            } else {
                &mut self.no_slice
            };
            return count.add(record);
        };
        self.deltas.push(*delta as f64);
        if *delta <= 0.0 {
            self.scoring.add(record);
            shares.iter().for_each(|(rule, share)| *self.shares.entry(rule).or_insert(0.0) += *share as f64);
            return;
        }
        self.search.add(record);
        match *fate {
            Fate::HeldAtEnd { gap, left_on_time } => {
                (if left_on_time { &mut self.held_left } else { &mut self.held_stuck }).add(record);
                self.held_gaps.push(gap as f64);
            }
            Fate::Pruned { by_width: true, after, gap } => {
                self.width.add(record);
                self.width_after.push(after);
                self.width_gaps.push(gap as f64);
            }
            Fate::Pruned { by_width: false, after, gap } => {
                self.chord_limit.add(record);
                self.chord_limit_after.push(after);
                self.chord_limit_gaps.push(gap as f64);
            }
            Fate::CutAtProposal => self.cut.add(record),
            Fate::NeverHeld { proposed, opened_later } => {
                self.never.add(record);
                if !proposed {
                    self.never_proposed.add(record);
                }
                if opened_later {
                    self.never_opened_later.add(record);
                }
            }
        }
    }
}

/// Returns the report for each of the named sets.
pub fn report(records: &[SpliceRecord], sets: &[String], rules: &RuleSet) -> String {
    let mut out = String::new();
    for set in sets {
        let members: Vec<&SpliceRecord> = records.iter().filter(|r| r.sets.contains(set)).collect();
        writeln!(out, "== {set} ==").unwrap();
        write_set(&mut out, &members, rules);
    }
    out
}

fn write_set(out: &mut String, records: &[&SpliceRecord], rules: &RuleSet) {
    let splits: Vec<Split> = splits();
    writeln!(out, "split: chords/frames all; unreadable; no slice; search (spliced higher); scoring (first-ranked higher); delta quantiles 10/25/50/75/90").unwrap();
    for (name, keeps) in &splits {
        let group = group_of(records, keeps.as_ref());
        write_counts(out, name, &group);
    }
    writeln!(out, "\nsearch side (spliced higher), in chords/frames:").unwrap();
    for (name, keeps) in splits.iter().filter(|(n, _)| !n.starts_with("level 0")) {
        write_search(out, name, &group_of(records, keeps.as_ref()));
    }
    writeln!(
        out,
        "\nscoring side (first-ranked higher): mean share per chord, + favours the reading ranked first"
    )
    .unwrap();
    for (name, keeps) in &splits {
        write_shares(out, name, &group_of(records, keeps.as_ref()), rules);
    }
    writeln!(out).unwrap();
}

fn splits() -> Vec<Split> {
    let mut splits: Vec<Split> = vec![("all".into(), Box::new(|_| true))];
    for (band, name) in LENGTH_NAMES.iter().enumerate() {
        splits.push((name.to_string(), Box::new(move |r| length_band(r.length) == band)));
    }
    for level in (0..5).rev() {
        splits.push((
            format!("level {}", LEVEL_NAMES[level]),
            Box::new(move |r| r.metric_level as usize == level),
        ));
    }
    splits.push(("key right".into(), Box::new(|r| r.key_right)));
    splits.push(("key wrong".into(), Box::new(|r| !r.key_right)));
    splits.push(("detail credits".into(), Box::new(|r| r.detail)));
    splits.push(("detail does not credit".into(), Box::new(|r| !r.detail)));
    let changes_inside =
        |r: &SpliceRecord| matches!(r.outcome, Outcome::Scored { top_changes_inside: true, .. });
    splits.push(("first-ranked changes segment inside".into(), Box::new(changes_inside)));
    splits.push(("first-ranked holds one segment".into(), Box::new(move |r| !changes_inside(r))));
    splits
}

fn length_band(length: f64) -> usize {
    LENGTH_BANDS.iter().position(|&bound| length <= bound + 1e-6).unwrap_or(LENGTH_BANDS.len())
}

fn group_of(records: &[&SpliceRecord], keeps: &dyn Fn(&SpliceRecord) -> bool) -> Group {
    let mut group = Group::default();
    records.iter().filter(|r| keeps(r)).for_each(|r| group.add(r));
    group
}

fn count(c: Count) -> String {
    format!("{}/{}", c.chords, c.frames)
}

fn write_counts(out: &mut String, name: &str, g: &Group) {
    let q = quantiles(&g.deltas)
        .map_or("-".into(), |q| q.values.iter().map(|v| format!("{v:+.2}")).collect::<Vec<_>>().join(" "));
    let scored = (g.search.chords + g.scoring.chords).max(1) as f64;
    let share = 100.0 * g.search.chords as f64 / scored;
    let frames = 100.0 * g.search.frames as f64 / (g.search.frames + g.scoring.frames).max(1) as f64;
    writeln!(
        out,
        "  {name:<28} {:>12}; {:>9}; {:>9}; search {:>11} ({share:.1}% chords, {frames:.1}% frames); scoring {:>11}; [{q}]",
        count(g.all), count(g.unreadable), count(g.no_slice), count(g.search), count(g.scoring)
    )
    .unwrap();
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len().max(1) as f64
}

fn write_search(out: &mut String, name: &str, g: &Group) {
    writeln!(
        out,
        "  {name:<28} held at end {} (left on time {}, mean gap {:.2}); pruned by width {} (after {:.2}q, gap {:.2}); by chord hypotheses {} (after {:.2}q, gap {:.2}); cut at proposal {}; never held {} (not proposed at the onset {}, opened later in the span {})",
        count(Count { chords: g.held_left.chords + g.held_stuck.chords, frames: g.held_left.frames + g.held_stuck.frames }),
        count(g.held_left),
        mean(&g.held_gaps),
        count(g.width),
        mean(&g.width_after),
        mean(&g.width_gaps),
        count(g.chord_limit),
        mean(&g.chord_limit_after),
        mean(&g.chord_limit_gaps),
        count(g.cut),
        count(g.never),
        count(g.never_proposed),
        count(g.never_opened_later),
    )
    .unwrap();
}

fn write_shares(out: &mut String, name: &str, g: &Group, rules: &RuleSet) {
    let chords = g.scoring.chords.max(1) as f64;
    let layer_of = |id: &str| rules.rules.iter().find(|r| r.id == id).map(|r| r.layer());
    let mut line = format!(
        "  {name:<28} ({} chords, mean delta {:+.2})",
        g.scoring.chords,
        -g.shares.values().sum::<f64>() / chords
    );
    for (layer, label) in [(Layer::Chord, "chord"), (Layer::Key, "key")] {
        let mut shares: Vec<(&str, f64)> = g
            .shares
            .iter()
            .filter(|(r, _)| layer_of(r) == Some(layer))
            .map(|(r, s)| (*r, s / chords))
            .collect();
        shares.sort_by(|a, b| b.1.abs().total_cmp(&a.1.abs()));
        let total: f64 = shares.iter().map(|s| s.1).sum();
        let top: Vec<String> = shares.iter().take(6).map(|(r, s)| format!("{r} {s:+.2}")).collect();
        write!(line, "\n      {label} layer {total:+.2}: {}", top.join(" · ")).unwrap();
    }
    writeln!(out, "{line}").unwrap();
}
