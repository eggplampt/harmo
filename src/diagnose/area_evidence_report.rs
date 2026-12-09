//! Prints the tables of the area evidence probe (see `area_evidence`).

use super::area_evidence::Passage;
use super::area_evidence_checks::{CHECKS, Check, Scope, holds_rule, rule_name};
use super::area_passages::{Leaving, PassageKind};
use crate::bench::quantiles::quantiles;
use std::collections::BTreeSet;

/// The four groups: the analyst's kind of passage, and whether the reading ranked first at the end agrees.
const GROUPS: [(PassageKind, bool, &str); 4] = [
    (PassageKind::Modulation, true, "mod right"),
    (PassageKind::Modulation, false, "mod wrong"),
    (PassageKind::Tonicization, true, "ton right"),
    (PassageKind::Tonicization, false, "ton wrong"),
];

/// Prints every table, with shares of frames out of `labeled`, the frames the main analyst labels.
pub fn print(passages: &[Passage], labeled: u64) {
    print_counts(passages, labeled);
    print_by_corpus(passages);
    print_numbers(passages);
    print_checks(passages);
    print_rules(passages, &[Scope::Passage, Scope::Heard]);
    print_rules(passages, &[Scope::Heard]);
    print_check_corpora(passages);
}

fn of_kind(passages: &[Passage], kind: PassageKind) -> Vec<&Passage> {
    passages.iter().filter(|p| p.kind == kind).collect()
}

fn group<'a>(passages: &'a [Passage], (kind, right, _): (PassageKind, bool, &str)) -> Vec<&'a Passage> {
    passages.iter().filter(|p| p.kind == kind && p.engine_is_right() == right).collect()
}

fn share(part: usize, whole: usize) -> f64 {
    if whole == 0 { 0.0 } else { 100.0 * part as f64 / whole as f64 }
}

fn print_counts(passages: &[Passage], labeled: u64) {
    println!("passages by the main analyst's reading and whether the reading ranked first takes the new key");
    println!("(it takes it when the new key is its local key on at least half the passage's frames);");
    println!(
        "'% set' is the passages' frames, 'lost' the frames whose local key the reading ranked first gets wrong"
    );
    println!("against the passage's kind, both as % of the set's labeled frames ({labeled})");
    println!(
        "{:<12}{:>9}{:>9}{:>8}{:>12}{:>8}{:>8}{:>8}",
        "group", "passages", "% set", "lost", "peer agrees", "back", "third", "end"
    );
    let total = labeled as usize;
    for spec in GROUPS {
        let members = group(passages, spec);
        let frames: u64 = members.iter().map(|p| p.frames()).sum();
        let peers: Vec<_> = members
            .iter()
            .filter_map(|p| p.peer_share.map(|s| (s >= 0.5) == (p.kind == PassageKind::Modulation)))
            .collect();
        let agrees = format!("{}/{}", peers.iter().filter(|&&a| a).count(), peers.len());
        let leaving = |l: Leaving| members.iter().filter(|p| p.leaving == l).count();
        let lost: f64 = members.iter().map(|p| p.lost_frames()).sum();
        println!(
            "{:<12}{:>9}{:>9.1}{:>8.1}{agrees:>12}{:>8}{:>8}{:>8}",
            spec.2,
            members.len(),
            share(frames as usize, total),
            100.0 * lost / total as f64,
            leaving(Leaving::Back),
            leaving(Leaving::Third),
            leaving(Leaving::End)
        );
    }
}

fn print_by_corpus(passages: &[Passage]) {
    println!("\nby corpus: passages, and the share the reading ranked first gets right");
    println!("{:<26}{:>8}{:>9}{:>8}{:>9}", "corpus", "mods", "% right", "tons", "% right");
    for corpus in corpora(passages) {
        let mine: Vec<Passage> = passages.iter().filter(|p| p.corpus == corpus).cloned().collect();
        let cells = [PassageKind::Modulation, PassageKind::Tonicization].map(|kind| {
            let members = of_kind(&mine, kind);
            let right = members.iter().filter(|p| p.engine_is_right()).count();
            format!("{:>8}{:>9.0}", members.len(), share(right, members.len()))
        });
        println!("{corpus:<26}{}", cells.join(""));
    }
}

fn corpora(passages: &[Passage]) -> BTreeSet<String> {
    passages.iter().map(|p| p.corpus.clone()).collect()
}

type Number = (&'static str, fn(&Passage) -> Option<f64>);

const NUMBERS: [Number; 15] = [
    ("length (quarters)", |p| Some(p.features.quarters)),
    ("chord changes", |p| Some(p.features.chord_changes as f64)),
    ("distinct chords in new key", |p| Some(p.features.distinct_in_new as f64)),
    ("old tonic sounds (% frames)", |p| Some(100.0 * p.features.old_tonic_share)),
    ("new key's own tones (% frames)", |p| Some(100.0 * p.features.new_tone_share)),
    ("old key's own tones after (%)", |p| p.features.old_tone_after_new.map(|s| 100.0 * s)),
    ("new tonic chord (% frames)", |p| Some(100.0 * p.features.tonic_share)),
    ("new tonic arrivals", |p| Some(p.features.tonic_arrivals as f64)),
    ("cadence at (quarters in)", |p| p.features.authentic_cadence),
    ("in-key stretch (quarters)", |p| Some(p.features.stretch.quarters)),
    ("in-key stretch: chord changes", |p| Some(p.features.stretch.chord_changes as f64)),
    ("in-key stretch: distinct chords", |p| Some(p.features.stretch.distinct as f64)),
    ("in-key stretch: tonic arrivals", |p| Some(p.features.stretch.tonic_arrivals as f64)),
    ("stretch to old tonic (quarters)", |p| Some(p.features.stretch_without_old_tonic.quarters)),
    ("stretch to old tonic: changes", |p| Some(p.features.stretch_without_old_tonic.chord_changes as f64)),
];

fn print_numbers(passages: &[Passage]) {
    println!("\nmedians (and quartiles) by group");
    println!("{:<32}{}", "", GROUPS.map(|g| format!("{:>18}", g.2)).join(""));
    for (name, value) in NUMBERS {
        let cells = GROUPS.map(|spec| {
            let values: Vec<f64> = group(passages, spec).iter().filter_map(|p| value(p)).collect();
            quantiles(&values)
                .map_or("-".into(), |q| format!("{:.0} ({:.0}-{:.0})", q.values[2], q.values[1], q.values[3]))
        });
        println!("{name:<32}{}", cells.map(|c| format!("{c:>18}")).join(""));
    }
}

/// Balanced accuracy of a check that predicts modulation where it holds.
fn balanced_accuracy(passages: &[Passage], holds: &dyn Fn(&Passage) -> bool) -> f64 {
    let rate = |kind| {
        let members = of_kind(passages, kind);
        share(members.iter().filter(|p| holds(p)).count(), members.len())
    };
    (rate(PassageKind::Modulation) + 100.0 - rate(PassageKind::Tonicization)) / 2.0
}

fn rate(members: &[&Passage], check: &Check) -> f64 {
    share(members.iter().filter(|p| (check.holds)(p)).count(), members.len())
}

fn print_checks(passages: &[Passage]) {
    let engine = balanced_accuracy(passages, &|p: &Passage| p.engine_modulates());
    println!("\nfeatures: % of passages in each group where each holds; LR is % in mods over % in tons;");
    println!(
        "bal is the balanced accuracy of reading a modulation where it holds (the first-ranked reading's own: {engine:.1})"
    );
    println!(
        "scope: 'passage' is measured within the analyst's passage, 'heard' from its start over the chords"
    );
    println!("that fit the new key wherever the analyst's passage ends, 'after' once the music has moved on");
    println!(
        "{:<35}{:>5}{:>5}{:>6}{:>6}{}  scope   known",
        "feature",
        "mods",
        "tons",
        "LR",
        "bal",
        GROUPS.map(|g| format!("{:>10}", g.2)).join("")
    );
    for check in CHECKS {
        let (mods, tons) =
            (of_kind(passages, PassageKind::Modulation), of_kind(passages, PassageKind::Tonicization));
        let (m, t) = (rate(&mods, &check), rate(&tons, &check));
        let ratio = if t > 0.0 { format!("{:.1}", m / t) } else { "inf".into() };
        let cells = GROUPS.map(|spec| format!("{:>10.0}", rate(&group(passages, spec), &check)));
        let bal = balanced_accuracy(passages, &|p: &Passage| (check.holds)(p));
        let scope = format!("{:?}", check.scope).to_lowercase();
        println!(
            "{:<35}{m:>5.0}{t:>5.0}{ratio:>6}{bal:>6.1}{}  {scope:<8}{}",
            check.name,
            cells.join(""),
            check.known
        );
    }
}

/// Prints the best rules that combine two features of the given scopes, by balanced accuracy,
/// with how many of the first-ranked reading's wrong passages each gets right.
fn print_rules(passages: &[Passage], scopes: &[Scope]) {
    let usable: Vec<usize> = (0..CHECKS.len()).filter(|&i| scopes.contains(&CHECKS[i].scope)).collect();
    let mut rules = Vec::new();
    for &a in &usable {
        for &b in usable.iter().filter(|&&b| b > a) {
            for form in 0..4 {
                let bal = balanced_accuracy(passages, &|p: &Passage| holds_rule(p, (a, b), form));
                rules.push((bal, a, b, form));
            }
        }
    }
    rules.sort_by(|x, y| y.0.total_cmp(&x.0));
    let wrong: Vec<&Passage> = passages.iter().filter(|p| !p.engine_is_right()).collect();
    let right: Vec<&Passage> = passages.iter().filter(|p| p.engine_is_right()).collect();
    let agrees = |p: &Passage, (a, b, form): (usize, usize, usize)| {
        holds_rule(p, (a, b), form) == (p.kind == PassageKind::Modulation)
    };
    println!("\nbest two-feature rules over {scopes:?} features (read a modulation where the rule holds);");
    println!(
        "'fixes' is the share of the first-ranked reading's wrong passages the rule gets right, 'keeps' of its right ones"
    );
    println!("{:<70}{:>6}{:>7}{:>7}", "rule", "bal", "fixes", "keeps");
    for &(bal, a, b, form) in rules.iter().take(6) {
        let fixes = share(wrong.iter().filter(|p| agrees(p, (a, b, form))).count(), wrong.len());
        let keeps = share(right.iter().filter(|p| agrees(p, (a, b, form))).count(), right.len());
        println!("{:<70}{bal:>6.1}{fixes:>7.0}{keeps:>7.0}", rule_name((a, b), form));
    }
}

/// Prints, for each corpus, the balanced accuracy of the reading ranked first at the end and of the two features
/// of each scope that best separate the kinds over all corpora,
/// and the share of tonicizations that apply chords other than dominants to the new key.
fn print_check_corpora(passages: &[Passage]) {
    let bal = |c: &Check| balanced_accuracy(passages, &|p: &Passage| (c.holds)(p));
    let best = |scope: Scope| {
        let mut ranked: Vec<&Check> = CHECKS.iter().filter(|c| c.scope == scope).collect();
        ranked.sort_by(|a, b| bal(b).total_cmp(&bal(a)));
        ranked.into_iter().take(2)
    };
    let shown: Vec<&Check> = best(Scope::Passage).chain(best(Scope::Heard)).collect();
    println!(
        "\nbalanced accuracy by corpus: the first-ranked reading's, then features; 'ton beyond V' is the % of"
    );
    println!("tonicizations that apply chords other than dominants to the new key (an annotation habit)");
    for (i, check) in shown.iter().enumerate() {
        println!("  f{}: {}", i + 1, check.name);
    }
    let heading =
        shown.iter().enumerate().map(|(i, _)| format!("{:>7}", format!("f{}", i + 1))).collect::<String>();
    println!("{:<24}{:>6}{:>6}{:>8}{heading}{:>14}", "corpus", "mods", "tons", "engine", "ton beyond V");
    for corpus in corpora(passages) {
        let mine: Vec<Passage> = passages.iter().filter(|p| p.corpus == corpus).cloned().collect();
        let tons = of_kind(&mine, PassageKind::Tonicization);
        let beyond = share(tons.iter().filter(|p| p.applies_beyond_dominant).count(), tons.len());
        let engine = balanced_accuracy(&mine, &|p: &Passage| p.engine_modulates());
        let cells: String = shown
            .iter()
            .map(|c| format!("{:>7.1}", balanced_accuracy(&mine, &|p: &Passage| (c.holds)(p))))
            .collect();
        let mods = of_kind(&mine, PassageKind::Modulation).len();
        println!("{corpus:<24}{mods:>6}{:>6}{engine:>8.1}{cells}{beyond:>14.0}", tons.len());
    }
}
