//! The table of the round 14 embellishment probe: the share of missed, false and shared chord changes
//! with each feature and each joint condition, in changes and in frames, and the ratio of the missed
//! share to the false share.

use super::probe_succession_embellish::{GROUPS, Profile};
use std::fmt::Write;

/// Joint conditions as indices into the features: a bass step in, b bass step out or back,
/// c onset below the beat, d the same chord or function on both sides.
const CONDITIONS: [(&str, &[usize]); 8] = [
    ("a step in", &[0]),
    ("b step out/back", &[1]),
    ("c weak onset", &[2]),
    ("d same both sides", &[3]),
    ("a+b", &[0, 1]),
    ("a+b+c", &[0, 1, 2]),
    ("a+b+d", &[0, 1, 3]),
    ("a+b+c+d", &[0, 1, 2, 3]),
];

pub fn report(profiles: &[Profile]) -> String {
    let mut out = String::new();
    let totals = [0, 1, 2].map(|g| tally(profiles, g, |_| true));
    let names = [0, 1, 2].map(|g| format!("{} {}/{}", GROUPS[g], totals[g].0, totals[g].1));
    writeln!(out, "share of changes % (share of frames %); LR = missed share / false share").unwrap();
    writeln!(
        out,
        "{:<20} {:>22} {:>22} {:>22} {:>13}",
        "", names[0], names[1], names[2], "LR changes/frames"
    )
    .unwrap();
    for (name, features) in CONDITIONS {
        row(&mut out, name, &totals, |g| tally(profiles, g, |p| features.iter().all(|&f| p.features[f])));
    }
    for level in (0..=4).rev() {
        let name = format!("metric level {level}");
        row(&mut out, &name, &totals, |g| tally(profiles, g, |p| p.level == level));
    }
    out
}

fn tally(profiles: &[Profile], group: usize, keep: impl Fn(&Profile) -> bool) -> (usize, usize) {
    let kept = profiles.iter().filter(|p| p.group == group && keep(p));
    kept.fold((0, 0), |(n, f), p| (n + 1, f + p.frames))
}

fn row(out: &mut String, name: &str, totals: &[(usize, usize); 3], count: impl Fn(usize) -> (usize, usize)) {
    let shares: Vec<(f64, f64)> = (0..3)
        .map(|g| {
            let (n, f) = count(g);
            (100.0 * n as f64 / totals[g].0.max(1) as f64, 100.0 * f as f64 / totals[g].1.max(1) as f64)
        })
        .collect();
    let cells: Vec<String> = shares.iter().map(|(n, f)| format!("{n:.1} ({f:.1})")).collect();
    let ratio = |a: f64, b: f64| if b > 0.0 { format!("{:.2}", a / b) } else { "-".into() };
    let lr = format!("{}/{}", ratio(shares[0].0, shares[1].0), ratio(shares[0].1, shares[1].1));
    writeln!(out, "{name:<20} {:>22} {:>22} {:>22} {lr:>13}", cells[0], cells[1], cells[2]).unwrap();
}
