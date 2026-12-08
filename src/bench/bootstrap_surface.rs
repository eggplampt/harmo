//! Bootstrap intervals for the change in root and chord accuracy in the clear and hard classes
//! of the surface split.

use super::bootstrap::{Interval, PairedPiece, RESAMPLES, bootstrap};
use super::report::{RunRecord, SetRecord};
use super::runner::PieceResult;
use super::surface_counts::{ClassCounts, SurfaceCounts};
use std::collections::HashMap;

const SEED: u64 = 3;

type ClassOf = fn(&SurfaceCounts) -> ClassCounts;

const CLASSES: [(&str, ClassOf); 2] = [("clear", |s| s.clear), ("hard", |s| s.hard())];

/// Prints, for each set, the change in root and chord accuracy in the clear and hard classes,
/// with a 95% interval from resampling the set's pieces, paired by id.
/// Pieces missing from either run, or without the split in the previous run, are left out.
pub fn print_surface_intervals(sets: &[SetRecord], results: &[PieceResult], previous: &RunRecord) {
    let old: HashMap<&str, &SurfaceCounts> =
        previous.pieces.iter().filter_map(|p| Some((p.id.as_str(), p.surface.as_ref()?))).collect();
    if old.is_empty() {
        println!("surface split, 95% vs previous: the previous run lacks the split");
        return;
    }
    for set in sets {
        let members: Vec<&PieceResult> =
            results.iter().filter(|r| set.name == "all" || r.sets.contains(&set.name)).collect();
        let cells: Vec<String> = CLASSES
            .iter()
            .filter_map(|&(name, class)| {
                let pieces = paired_pieces(&members, &old, class);
                if pieces.is_empty() {
                    return None;
                }
                let intervals = bootstrap(&pieces, RESAMPLES, SEED);
                Some(format!(
                    "{name} root {}  chord {}",
                    format_interval(&intervals[0]),
                    format_interval(&intervals[1])
                ))
            })
            .collect();
        if !cells.is_empty() {
            println!("surface split, 95% vs previous: {:<22} {}", set.name, cells.join("   "));
        }
    }
}

/// Pairs each piece's root and chord accuracy in one class with the previous run's,
/// weighting each piece by its frames in the class and leaving out pieces with none.
pub fn paired_pieces(
    members: &[&PieceResult],
    old: &HashMap<&str, &SurfaceCounts>,
    class: ClassOf,
) -> Vec<PairedPiece> {
    let pair = |r: &&PieceResult| {
        let (now, before) = (class(&r.surface), class(old.get(r.id.as_str())?));
        let frames = now.frames as f64;
        let change = |new: u64, old: u64| new as f64 - frames * rate(old, before.frames);
        (now.frames > 0).then(|| PairedPiece {
            frames,
            weighted_changes: vec![change(now.root, before.root), change(now.chord, before.chord)],
        })
    };
    members.iter().filter_map(pair).collect()
}

fn rate(part: u64, whole: u64) -> f64 {
    if whole == 0 { 0.0 } else { part as f64 / whole as f64 }
}

fn format_interval(interval: &Interval) -> String {
    format!("{:+.3} [{:+.3},{:+.3}]", interval.change, interval.low, interval.high)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn result(id: &str, clear: ClassCounts) -> PieceResult {
        let mut result = crate::bench::bootstrap_coverage::tests::result(id, 0, 0);
        result.surface = SurfaceCounts { clear, ..Default::default() };
        result
    }

    #[test]
    fn a_piece_pairs_its_change_in_frames_right_within_the_class() {
        let new = result("a", ClassCounts { frames: 10, root: 8, chord: 5, ..Default::default() });
        let before = SurfaceCounts {
            clear: ClassCounts { frames: 10, root: 6, chord: 5, ..Default::default() },
            ..Default::default()
        };
        let old = HashMap::from([("a", &before)]);
        let pieces = paired_pieces(&[&new], &old, CLASSES[0].1);
        assert_eq!(pieces, vec![PairedPiece { frames: 10.0, weighted_changes: vec![2.0, 0.0] }]);
    }

    #[test]
    fn pieces_without_frames_in_the_class_are_left_out() {
        let new = result("a", ClassCounts::default());
        let before = SurfaceCounts::default();
        let old = HashMap::from([("a", &before)]);
        assert!(paired_pieces(&[&new], &old, CLASSES[1].1).is_empty());
    }
}
