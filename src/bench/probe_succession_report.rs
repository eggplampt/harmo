//! Tables of the round 14 succession probe: at each kind of site, how often the succession score
//! favours the analyst's reading, the first-ranked reading's, or neither, counted in sites and in frames.

use super::probe_succession::{KINDS, SCORINGS, ScoredSite};
use super::probe_succession_score::Scoring;
use super::probe_succession_sites::SiteKind;
use std::fmt::Write;

/// Sites and frames in three classes.
#[derive(Default, Clone, Copy)]
struct Split {
    sites: [usize; 3],
    frames: [usize; 3],
}

impl Split {
    fn add(&mut self, class: usize, frames: usize) {
        self.sites[class] += 1;
        self.frames[class] += frames;
    }
}

pub fn report(sites: &[ScoredSite]) -> String {
    let mut out = String::new();
    writeln!(out, "Summed move scores over each site: favours analyst / engine / tie").unwrap();
    header(&mut out, ["analyst", "engine", "tie"]);
    for key_right in [true, false] {
        for (index, scoring) in SCORINGS.iter().enumerate() {
            for kind in KINDS {
                let picked = sites.iter().filter(|s| s.site.kind == kind && s.site.key_right == key_right);
                let split = split(picked, |s| compare(s.sums[index]));
                row(&mut out, &label(kind, key_right, *scoring), &split);
            }
        }
    }
    writeln!(out, "\nScore of the move into the extra chord: +1 / 0 / -1").unwrap();
    header(&mut out, ["+1", "0", "-1"]);
    for key_right in [true, false] {
        for (index, scoring) in SCORINGS.iter().enumerate() {
            for kind in [SiteKind::Missed, SiteKind::False] {
                let picked = sites.iter().filter(|s| s.site.kind == kind && s.site.key_right == key_right);
                let split = split(picked, |s| s.own[index].map_or(1, |m| (1 - m) as usize));
                row(&mut out, &label(kind, key_right, *scoring), &split);
            }
        }
    }
    out
}

fn split<'a>(sites: impl Iterator<Item = &'a ScoredSite>, class: impl Fn(&ScoredSite) -> usize) -> Split {
    let mut split = Split::default();
    sites.for_each(|s| split.add(class(s), s.frames));
    split
}

fn compare((analyst, engine): (i32, i32)) -> usize {
    match analyst.cmp(&engine) {
        std::cmp::Ordering::Greater => 0,
        std::cmp::Ordering::Less => 1,
        std::cmp::Ordering::Equal => 2,
    }
}

fn label(kind: SiteKind, key_right: bool, scoring: Scoring) -> String {
    let kind = match kind {
        SiteKind::Missed => "missed",
        SiteKind::False => "false",
        SiteKind::Different => "different",
    };
    let key = if key_right { "key right" } else { "key wrong" };
    let scoring = match scoring {
        Scoring::Chart => "chart",
        Scoring::Retrogression => "retrogressions",
        Scoring::RootMotion => "root motion",
    };
    format!("{kind}, {key}, {scoring}")
}

fn header(out: &mut String, classes: [&str; 3]) {
    let [a, b, c] = classes;
    writeln!(out, "{:<38} {:>6}  {:>17}  {:>26}", "", "sites", format!("{a}/{b}/{c} %"), "frames").unwrap();
}

fn row(out: &mut String, label: &str, split: &Split) {
    let total = split.sites.iter().sum::<usize>().max(1) as f64;
    let shares = split.sites.map(|n| format!("{:.0}", 100.0 * n as f64 / total)).join("/");
    let frames = split.frames.map(|n| n.to_string()).join(" / ");
    writeln!(out, "{label:<38} {:>6}  {shares:>17}  {frames:>26}", split.sites.iter().sum::<usize>())
        .unwrap();
}
