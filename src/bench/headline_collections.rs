//! The check on collections: for each figure that decides whether a change is kept, and for the order,
//! the collection that a change leaves worst off, and in which group. The alternatives of the key alone and
//! of the chord alone are judged per moment, by their unexplained alternatives.

use super::headline_figures::{Figure, Layer};
use super::headline_table::Table;
use super::report_headline::Headline;
use crate::results::set_names::row_name;

const SENTENCE: &str = "Collections: no collection more than one point worse in any group above.";

/// The figures checked collection by collection, with their row labels.
const FIGURES: [(&str, Figure); 8] = [
    ("best offered", Figure::Best(Layer::Whole)),
    ("alternatives", Figure::Alternatives(Layer::Whole)),
    ("both views offered", Figure::BothOffered),
    ("best offered, key", Figure::Best(Layer::Key)),
    ("best offered, chord", Figure::Best(Layer::Chord)),
    ("alternatives per moment, key", Figure::AlternativesPerMoment(Layer::Key)),
    ("alternatives per moment, chord", Figure::AlternativesPerMoment(Layer::Chord)),
    ("order", Figure::Order),
];

/// How a figure can get worse: the name of the share, and its change from the changes of the figure's values,
/// signed so that a rise is worse.
type Worsening = (&'static str, fn(&[f64]) -> f64);

/// For a figure by group, a frame that moves from one group to the next better one is no loss, so the groups
/// are judged by the shares at least that good: right, right or written differently, and not unexplained.
const BY_GROUP: [Worsening; 3] =
    [("right", |d| -d[0]), ("right or written differently", |d| -(d[0] + d[1])), ("unexplained", |d| d[3])];
const BY_LAYER: [Worsening; 3] = [("key", |d| -d[0]), ("chord", |d| -d[1]), ("key and chord", |d| -d[2])];
const BY_SHARED_LAYER: [Worsening; 3] = [("whole", |d| -d[0]), ("key", |d| -d[1]), ("chord", |d| -d[2])];
const BY_SHARE: [Worsening; 1] = [("share", |d| d[0])];
/// Leaving out a reading lowers the acceptable alternatives per moment without harm, so only a rise in the
/// unexplained ones per moment counts.
const PER_MOMENT: [Worsening; 1] = [("unexplained", |d| d[3])];

/// Prints, for each set with collections, the collection worst off in each figure: its group and change.
pub fn print_collections(headline: &Headline) {
    print_worst_collections(headline, SENTENCE, &FIGURES);
}

/// Prints the sentence, then, for each set with collections, the collection worst off in each of `figures`.
pub fn print_worst_collections(headline: &Headline, sentence: &str, figures: &[(&str, Figure)]) {
    println!("\n{sentence}");
    for (set, collections) in headline.sets.iter().filter(|(_, collections)| !collections.is_empty()) {
        let columns = ["collection", "group", "change"].map(String::from).to_vec();
        let mut table = Table::new(set, columns);
        for &(name, figure) in figures {
            if let Some((collection, group, change)) = worst(headline, collections, figure) {
                let decimals = if matches!(figure, Figure::AlternativesPerMoment(_)) { 4 } else { 1 };
                let change = format!("{change:+.decimals$}");
                table.row(name, vec![row_name(&collection), group.to_string(), change]);
            }
        }
        print!("\n{}", table.render());
    }
}

/// Returns the collection that the change leaves worst off in the figure, the group, and the change in its share,
/// a fall where a fall is worse.
fn worst(headline: &Headline, collections: &[String], figure: Figure) -> Option<(String, &'static str, f64)> {
    let ways: &[Worsening] = match figure {
        Figure::BothOffered => &BY_LAYER,
        Figure::SharedKept => &BY_SHARED_LAYER,
        Figure::Order => &BY_SHARE,
        Figure::AlternativesPerMoment(_) => &PER_MOMENT,
        _ => &BY_GROUP,
    };
    let candidates = collections.iter().filter_map(|collection| {
        let values = headline.values(collection, figure)?;
        let before = values.before?;
        let changes: Vec<f64> =
            values.after.iter().zip(&before).map(|(after, before)| after - before).collect();
        let judged = ways.iter().map(|(group, worsening)| (*group, worsening(&changes)));
        let (group, worse) =
            judged.filter(|(_, worse)| worse.is_finite()).max_by(|a, b| a.1.total_cmp(&b.1))?;
        Some((collection.clone(), group, worse))
    });
    let (collection, group, worse) = candidates.max_by(|a, b| a.2.total_cmp(&b.2))?;
    let is_rise = matches!(group, "unexplained" | "share");
    Some((collection, group, if is_rise { worse } else { -worse }))
}
