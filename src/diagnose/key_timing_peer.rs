//! Prints how two analysts place the same changes of key, beside the first-ranked reading's late and early runs,
//! on pieces with a second analysis (see `key_timing`).

use super::key_timing::{PeerBoundary, PieceTiming};
use super::key_timing_report::describe;
use super::report_text::percent;
use crate::bench::quantiles::quantiles;

/// How a second analyst's change of key lies against a late or early run of the reading ranked first at the end.
const PEER_NAMES: [&str; 4] = [
    "second analyst makes no such change",
    "same frame",
    "displaced the engine's way",
    "displaced the other way",
];

pub fn print_peer(pieces: &[&PieceTiming]) {
    let paired: Vec<&PieceTiming> = pieces.iter().copied().filter(|p| p.peer.is_some()).collect();
    if paired.is_empty() {
        return;
    }
    let frames: u64 = paired.iter().map(|p| p.frames).sum();
    let changes: u64 = paired.iter().map(|p| p.main_changes).sum();
    let boundaries: Vec<&PeerBoundary> = paired.iter().flat_map(|p| p.peer.iter().flatten()).collect();
    let displaced: Vec<&PeerBoundary> = boundaries.iter().copied().filter(|b| b.shift != 0.0).collect();
    println!("  second analyst, on {} pieces with two analyses ({frames} frames)", paired.len());
    println!(
        "    main analyst's changes of key {changes}: second analyst makes the same change nearby {}, \
         at the same frame {}, displaced {}",
        boundaries.len(),
        boundaries.len() - displaced.len(),
        displaced.len()
    );
    let window: u64 =
        displaced.iter().map(|b| (b.shift.abs() / crate::bench::frames::FRAME).round() as u64).sum();
    println!(
        "    frames between displaced changes (practice): {window} ({:.2}% of frames)",
        percent(window, frames)
    );
    let mut engine = [0; 3];
    for boundary in &displaced {
        engine.iter_mut().zip(boundary.engine).for_each(|(e, b)| *e += b);
    }
    println!(
        "    reading ranked first there: main analyst's key {} · second analyst's {} · neither {}",
        engine[0], engine[1], engine[2]
    );
    let shifts: Vec<f64> = displaced.iter().map(|b| b.shift.abs()).collect();
    let bars: Vec<f64> = displaced.iter().map(|b| b.shift_bars.abs()).collect();
    println!("    displacement, quarters {}", describe(&quantiles(&shifts)));
    println!("    displacement, bars     {}", describe(&quantiles(&bars)));
    print_engine_runs(&paired);
}

fn print_engine_runs(paired: &[&PieceTiming]) {
    for class in ["late", "early"] {
        let runs: Vec<_> =
            paired.iter().flat_map(|p| &p.runs).filter(|r| r.is_sustained && r.class == class).collect();
        let mut counts = [(0, 0); 4];
        for run in &runs {
            let side = match run.peer_shift {
                None => 0,
                Some(0.0) => 1,
                Some(s) if (s > 0.0) == (class == "late") => 2,
                Some(_) => 3,
            };
            counts[side] = (counts[side].0 + 1, counts[side].1 + (run.end - run.start) as u64);
        }
        let cells: Vec<String> =
            PEER_NAMES.iter().zip(counts).map(|(n, (r, f))| format!("{n} {r} runs/{f} frames")).collect();
        println!("    engine's {class} runs: {}", cells.join(" · "));
        let distances: Vec<f64> = runs.iter().filter_map(|r| r.placement).map(|p| p.distance).collect();
        println!("      engine's distance, quarters {}", describe(&quantiles(&distances)));
    }
}
