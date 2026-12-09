//! Prints the tables of the key timing probe (see `key_timing`) for a benchmark set.

use super::key_timing::{PieceTiming, TimingRun};
use super::key_timing_class::{CLASS_NAMES, THROUGHOUT};
use super::report_text::percent;
use crate::bench::quantiles::{Quantiles, quantiles};
use std::collections::BTreeMap;

const BEAM_NAMES: [&str; 3] = ["offered", "below the offer", "absent"];
/// Column headings for the classes, in the order of `CLASS_NAMES`.
const CLASS_COLUMNS: [&str; 7] = ["surround", "late", "early", "exp ton", "eng ton", "through", "other"];

/// Prints every table for the pieces of set `name`.
pub fn print_set(pieces: &[&PieceTiming], name: &str) {
    let frames: u64 = pieces.iter().map(|p| p.frames).sum();
    let runs: Vec<&TimingRun> = pieces.iter().flat_map(|p| &p.runs).collect();
    let sustained: Vec<&TimingRun> = runs.iter().copied().filter(|r| r.is_sustained).collect();
    println!("{name}: {} pieces, {frames} labeled frames", pieces.len());
    print_classes(&runs, &sustained, frames);
    print_distances(&sustained);
    print_beam(&sustained);
    print_placements(&sustained);
    print_tonicization(&sustained);
    super::key_timing_peer::print_peer(pieces);
}

/// Prints, for each set, the share of its frames in each class of sustained run.
pub fn print_by_set(pieces: &[PieceTiming], set_names: &[String]) {
    println!("\nsustained key-error frames by class and set (% of the set's labeled frames)");
    println!("{:<29}{}", "set", CLASS_COLUMNS.map(|c| format!("{c:>9}")).join(""));
    for name in set_names {
        let members: Vec<&PieceTiming> = pieces.iter().filter(|p| p.sets.contains(name)).collect();
        let frames: u64 = members.iter().map(|p| p.frames).sum();
        if frames == 0 {
            continue;
        }
        let sustained = members.iter().flat_map(|p| &p.runs).filter(|r| r.is_sustained);
        let mut by_class = [0; CLASS_NAMES.len()];
        for run in sustained {
            by_class[class_index(run)] += length(run);
        }
        let cells = by_class.map(|f| format!("{:>9.1}", percent(f, frames))).join("");
        println!("{name:<29}{cells}");
    }
}

fn class_index(run: &TimingRun) -> usize {
    CLASS_NAMES.iter().position(|&c| c == run.class).expect("runs have a known class")
}

fn length(run: &TimingRun) -> u64 {
    (run.end - run.start) as u64
}

fn of_class<'a>(runs: &[&'a TimingRun], class: &str) -> Vec<&'a TimingRun> {
    runs.iter().copied().filter(|r| r.class == class).collect()
}

fn print_classes(runs: &[&TimingRun], sustained: &[&TimingRun], frames: u64) {
    let total: u64 = runs.iter().map(|r| length(r)).sum();
    println!(
        "  class                                 frames  % frames  % key err   runs  median run (quarters)"
    );
    let row = |name: &str, runs: &[&TimingRun]| {
        let count: u64 = runs.iter().map(|r| length(r)).sum();
        let shares = (percent(count, frames), percent(count, total));
        let lengths: Vec<f64> = runs.iter().map(|r| length(r) as f64 * crate::bench::frames::FRAME).collect();
        let median = quantiles(&lengths).map_or(0.0, |q| q.values[2]);
        println!("  {name:<36}{count:>8}{:>10.2}{:>11.1}{:>7}{median:>10.1}", shares.0, shares.1, runs.len());
    };
    for class in CLASS_NAMES {
        row(class, &of_class(sustained, class));
    }
    row("all sustained", sustained);
    row("brief (all classes)", &runs.iter().copied().filter(|r| !r.is_sustained).collect::<Vec<_>>());
    row("all key errors", runs);
}

fn print_distances(sustained: &[&TimingRun]) {
    println!("  distance from the analyst's change (quantiles 10/25/50/75/90, max; weighted by run)");
    for class in ["late", "early"] {
        let placements: Vec<_> = of_class(sustained, class).iter().filter_map(|r| r.placement).collect();
        let touching: Vec<_> = placements.iter().filter(|p| p.touches_boundary).collect();
        println!("    {class}: {} runs, {} touching the analyst's change", placements.len(), touching.len());
        for (name, group) in [("all", placements.iter().collect::<Vec<_>>()), ("touching", touching)] {
            let quarters: Vec<f64> = group.iter().map(|p| p.distance).collect();
            let bars: Vec<f64> = group.iter().map(|p| p.distance_bars).collect();
            println!("      {name}, quarters {}", describe(&quantiles(&quarters)));
            println!("      {name}, bars     {}", describe(&quantiles(&bars)));
        }
    }
}

fn print_beam(sustained: &[&TimingRun]) {
    println!("  the analyst's key in the beam two quarters later (% of the class's frames)");
    for class in CLASS_NAMES {
        let mut counts = [0; 3];
        for run in of_class(sustained, class) {
            counts.iter_mut().zip(run.beam).for_each(|(c, b)| *c += b);
        }
        let total = counts.iter().sum();
        let cells: Vec<String> =
            BEAM_NAMES.iter().zip(counts).map(|(n, c)| format!("{n} {:.1}", percent(c, total))).collect();
        println!("    {class:<36}{}", cells.join(" · "));
    }
}

fn print_placements(sustained: &[&TimingRun]) {
    println!("  where the reading ranked first changes key, against the analyst's change");
    for class in ["late", "early"] {
        let mut outcomes: BTreeMap<(&str, bool), (u64, u64)> = BTreeMap::new();
        for run in of_class(sustained, class) {
            let outcome = run.placement.expect("late and early runs are placed").outcome;
            let entry = outcomes.entry((outcome, run.area_share >= THROUGHOUT)).or_default();
            *entry = (entry.0 + 1, entry.1 + length(run));
        }
        for ((outcome, skips), (count, frames)) in outcomes {
            let coverage = if skips { "covering" } else { "not covering" };
            println!("    {class}, {outcome}, {coverage} 3/4 of the area: {count} runs, {frames} frames");
        }
        let placements: Vec<_> = of_class(sustained, class).iter().filter_map(|r| r.placement).collect();
        let quarters: Vec<f64> = placements.iter().filter_map(|p| p.offset).collect();
        let bars: Vec<f64> = placements.iter().filter_map(|p| p.offset_bars).collect();
        println!("      offset, quarters {}", describe(&quantiles(&quarters)));
        println!("      offset, bars     {}", describe(&quantiles(&bars)));
    }
}

fn print_tonicization(sustained: &[&TimingRun]) {
    println!("  runs in which a chord is applied to the other side's key (frames)");
    for class in CLASS_NAMES {
        let runs = of_class(sustained, class);
        let frames =
            |test: fn(&TimingRun) -> bool| runs.iter().filter(|r| test(r)).map(|r| length(r)).sum::<u64>();
        println!(
            "    {class:<36}expert applies to the engine's key {} · engine applies to the expert's key {}",
            frames(|r| r.expert_tonicizes),
            frames(|r| r.engine_tonicizes)
        );
    }
}

/// Formats quantiles as "n=12: 1.0 2.0 3.0 4.0 5.0, max 9.0".
pub fn describe(quantiles: &Option<Quantiles>) -> String {
    let Some(q) = quantiles else {
        return "none".into();
    };
    let values: Vec<String> = q.values.iter().map(|v| format!("{v:.1}")).collect();
    format!("n={}: {}, max {:.1}", q.count, values.join(" "), q.max)
}
