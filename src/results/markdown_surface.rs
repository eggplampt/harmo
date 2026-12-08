//! Renders the surface split: the final reading's accuracy where the notes under the expert's label
//! spell its chord and where they do not, on `tune`, `agreement-tune` and the test pieces.

use super::markdown_blocks::{details, named};
use super::markdown_table::{share, table};
use super::set_names::row_name;
use crate::bench::report::SetRecord;
use crate::bench::surface_counts::{ClassCounts, REPORTED_CLASSES, SurfaceCounts};

const SETS: [&str; 3] = ["tune", "agreement-tune", "anet-test"];

const INTRODUCTION: &str = "Each span of the main expert's label is classed by how well the notes sounding in it fit the expert's chord, each pitch class weighted by how long it sounds there. The span is **clear** when the expert's chord fits strictly better than every chord on another root, and **hard** otherwise; [docs/measures.md](docs/measures.md#the-surface-split) gives the fit. The split is for reports only and no rule uses it. **Share** is the percentage of the set's labelled frames in the class; root, chord and full are the percentages of the class's frames on which the final reading matches the main expert's exactly in that part.
";

const SHAPES_INTRODUCTION: &str = "The hard class divided into its shapes, checked in this order: **thin**, fewer than three of the chord's tones sound; **foreign**, tones outside the chord take more than a quarter of the sounding time; **third**, the best-fitting chord on another root lies a third away; and **other**. **Silent** spans have no sounding note. On pieces with two analyses, **experts agree** gives how often the two experts agree on the root and on the chord, and **final reading matches** how often the final reading has the root or chord where they agree on it.
";

pub fn render_surface(sets: &[SetRecord]) -> String {
    let sets = named(sets, &SETS, |s| &s.name);
    let split: Vec<(&str, &SurfaceCounts)> =
        sets.iter().filter_map(|s| Some((s.name.as_str(), s.surface.as_ref()?))).collect();
    if split.is_empty() {
        return String::new();
    }
    let shapes = format!("{SHAPES_INTRODUCTION}\n{}", shapes_table(&split));
    let body = format!(
        "{INTRODUCTION}\n{}\n{}",
        classes_table(&split),
        details("The hard class by shape, with the experts' agreement", &shapes)
    );
    details("Where the notes spell the expert's chord", &body)
}

fn classes_table(split: &[(&str, &SurfaceCounts)]) -> String {
    let header = [
        "set",
        "frames",
        "clear: share",
        "clear: root",
        "clear: chord",
        "clear: full",
        "hard: share",
        "hard: root",
        "hard: chord",
        "hard: full",
    ];
    let row = |(name, counts): &(&str, &SurfaceCounts)| {
        let labelled = counts.labelled();
        let mut cells = vec![row_name(name), labelled.to_string()];
        cells.extend(accuracy(&counts.clear, labelled));
        cells.extend(accuracy(&counts.hard(), labelled));
        cells
    };
    table(&header, &split.iter().map(row).collect::<Vec<_>>())
}

fn shapes_table(split: &[(&str, &SurfaceCounts)]) -> String {
    let header = [
        "set",
        "class",
        "share",
        "root",
        "chord",
        "full",
        "experts agree: root",
        "experts agree: chord",
        "final reading matches: root",
        "final reading matches: chord",
    ];
    let mut rows = Vec::new();
    for (name, counts) in split {
        for (class, class_name) in REPORTED_CLASSES {
            let counts_of_class = counts.reported(class);
            let mut cells = vec![row_name(name), class_name.trim().to_string()];
            cells.extend(accuracy(&counts_of_class, counts.labelled()));
            cells.extend(agreement(&counts_of_class));
            rows.push(cells);
        }
    }
    table(&header, &rows)
}

fn accuracy(counts: &ClassCounts, labelled: u64) -> [String; 4] {
    [
        share(counts.frames, labelled),
        share(counts.root, counts.frames),
        share(counts.chord, counts.frames),
        share(counts.full, counts.frames),
    ]
}

fn agreement(counts: &ClassCounts) -> [String; 4] {
    if counts.paired == 0 {
        return Default::default();
    }
    [
        share(counts.agree_root, counts.paired),
        share(counts.agree_chord, counts.paired),
        share(counts.consensus_root, counts.agree_root),
        share(counts.consensus_chord, counts.agree_chord),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_the_section_out_without_the_split() {
        assert_eq!(render_surface(&[]), "");
    }

    #[test]
    fn gives_the_clear_and_hard_shares_of_each_set() {
        let counts = SurfaceCounts {
            clear: ClassCounts { frames: 3, ..Default::default() },
            third: ClassCounts { frames: 1, ..Default::default() },
            ..Default::default()
        };
        let row = "| all of tune | 4 | 75.0 | 0.0 | 0.0 | 0.0 | 25.0 |";
        assert!(classes_table(&[("tune", &counts)]).contains(row));
    }
}
