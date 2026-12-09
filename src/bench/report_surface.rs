//! Prints the first-ranked reading's accuracy where the notes spell the expert's chord and where they do not.

use super::report::SetRecord;
use super::surface_counts::ClassCounts;

/// Prints, for each set, the share of labelled frames in the clear and hard classes of the surface split
/// and the first-ranked reading's root and chord accuracy in each.
pub fn print_surface(sets: &[SetRecord]) {
    let side = format!("{:>6} {:>6} {:>6}", "share", "root", "chord");
    println!("\n{:<28} {:>8}   clear: {side}   hard: {side}", "surface split (%)", "frames");
    for set in sets {
        let Some(surface) = &set.surface else {
            continue;
        };
        let labelled = surface.labelled();
        let (clear, hard) = (cells(&surface.clear, labelled), cells(&surface.hard(), labelled));
        println!("{:<28} {labelled:>8}          {clear}         {hard}", set.name);
    }
}

fn cells(counts: &ClassCounts, labelled: u64) -> String {
    format!(
        "{:>6.1} {:>6.1} {:>6.1}",
        rate(counts.frames, labelled),
        rate(counts.root, counts.frames),
        rate(counts.chord, counts.frames)
    )
}

fn rate(part: u64, whole: u64) -> f64 {
    if whole == 0 { 0.0 } else { 100.0 * part as f64 / whole as f64 }
}
