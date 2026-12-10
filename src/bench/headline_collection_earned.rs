//! The check on collections for the alternatives per moment, of whole readings, the key alone and the chord
//! alone: in each collection, the change in unexplained alternatives per moment beside the change in that layer's earned figure, so that a rise of more
//! than the limit can be read against whether the collection's own extra readings are earned two to one.

use super::bootstrap::Interval;
use super::headline_figures::{Figure, Layer};
use super::headline_table::{Table, interval_cell};
use super::report_headline::Headline;
use crate::results::set_names::row_name;

const SENTENCE: &str = "Collections, by layer: the change in unexplained alternatives per moment \
and in the earned figure. A rise of more than 0.01 counts against a change only where the earned figure's interval \
lies wholly below zero (marked).";

/// The largest rise in unexplained alternatives per moment that a collection may show whatever it earns.
const LIMIT: f64 = 0.01;
/// The index of the unexplained group among the alternatives' groups, and of each layer in the earned figure.
const UNEXPLAINED: usize = 3;
const LAYERS: [(Layer, usize); 3] = [(Layer::Whole, 0), (Layer::Key, 1), (Layer::Chord, 2)];

/// Prints, for each set with collections, each collection's change in unexplained alternatives per moment and
/// in the earned figure, by layer.
pub fn print_collection_earned(headline: &Headline) {
    println!("\n{SENTENCE}");
    for (set, collections) in headline.sets.iter().filter(|(_, collections)| !collections.is_empty()) {
        let columns = [
            "unexplained, whole",
            "earned, whole",
            "unexplained, key",
            "earned, key",
            "unexplained, chord",
            "earned, chord",
        ];
        let mut table = Table::new(set, columns.map(String::from).to_vec());
        for collection in collections {
            if let Some(cells) = cells(headline, collection) {
                table.row(&row_name(collection), cells);
            }
        }
        print!("\n{}", table.render());
    }
}

/// Returns a collection's cells: for each layer, the change in unexplained alternatives per moment, marked `!`
/// where it fails the check, and the change in the earned figure.
fn cells(headline: &Headline, collection: &str) -> Option<Vec<String>> {
    let earned = headline.values(collection, Figure::Earned)?.changes?;
    let mut cells = Vec::new();
    for (layer, index) in LAYERS {
        let rise = headline.values(collection, Figure::AlternativesPerMoment(layer))?.changes?;
        let (rise, earned) = (&rise[UNEXPLAINED], &earned[index]);
        let mark = if fails(rise, earned) { " !" } else { "" };
        cells.push(format!("{}{mark}", interval_cell(rise, 4)));
        cells.push(interval_cell(earned, 4));
    }
    Some(cells)
}

/// Reports whether a rise in unexplained alternatives per moment counts against a change: it exceeds the limit
/// and the layer's extra readings are not earned two to one.
fn fails(rise: &Interval, earned: &Interval) -> bool {
    rise.change > LIMIT && earned.high < 0.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn interval(change: f64, low: f64, high: f64) -> Interval {
        Interval { change, low, high }
    }

    #[test]
    fn an_earned_rise_does_not_count() {
        assert!(!fails(&interval(0.03, 0.02, 0.04), &interval(0.05, 0.01, 0.09)));
    }

    #[test]
    fn an_unearned_rise_counts() {
        assert!(fails(&interval(0.03, 0.02, 0.04), &interval(-0.05, -0.09, -0.01)));
    }
}
