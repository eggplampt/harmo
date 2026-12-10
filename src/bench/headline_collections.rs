//! The check on collections: for each figure that decides whether a change is kept, for the order,
//! and for how often the experts' shared reading is kept, the collection that a change leaves worst off, and in which group. The alternatives of the key alone and
//! of the chord alone are judged per moment, by their unexplained alternatives.

use super::headline_figures::{Figure, Layer};
use super::headline_table::Table;
use super::report_headline::Headline;
use crate::results::set_names::row_name;

const SENTENCE: &str = "Collections: no collection more than one point worse in any group above; where a \
collection offers another number of readings, its alternatives are judged per moment, no more than 0.01 worse.";

/// The figures checked collection by collection, with their row labels.
const FIGURES: [(&str, Figure); 9] = [
    ("best offered", Figure::Best(Layer::Whole)),
    ("alternatives", Figure::Alternatives(Layer::Whole)),
    ("both views offered", Figure::BothOffered),
    ("best offered, key", Figure::Best(Layer::Key)),
    ("best offered, chord", Figure::Best(Layer::Chord)),
    ("alternatives per moment, key", Figure::AlternativesPerMoment(Layer::Key)),
    ("alternatives per moment, chord", Figure::AlternativesPerMoment(Layer::Chord)),
    ("order", Figure::Order),
    ("experts' reading kept", Figure::SharedKept),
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
    println!("\n{SENTENCE}");
    for (set, collections) in headline.sets.iter().filter(|(_, collections)| !collections.is_empty()) {
        let columns = ["collection", "group", "change"].map(String::from).to_vec();
        let mut table = Table::new(set, columns);
        for (name, figure) in FIGURES {
            if let Some(worst) = worst(headline, collections, figure) {
                let decimals = if worst.is_per_moment { 4 } else { 1 };
                let group = if worst.is_per_moment && figure == Figure::Alternatives(Layer::Whole) {
                    format!("{} per moment", worst.group)
                } else {
                    worst.group.to_string()
                };
                let change = format!("{:+.decimals$}", worst.change);
                table.row(name, vec![row_name(&worst.collection), group, change]);
            }
        }
        print!("\n{}", table.render());
    }
}

/// The collection that a change leaves worst off in a figure.
struct Worst {
    collection: String,
    group: &'static str,
    /// The change in the group's share, or in its number per moment, a fall where a fall is worse.
    change: f64,
    is_per_moment: bool,
}

/// How much worse a change per moment is than a change in a share of the same size in points: the limit per
/// moment, 0.01, stands where the limit on a share stands at about one point.
const PER_MOMENT_SCALE: f64 = 100.0;

/// Returns the collection that the change leaves worst off in the figure. The alternatives of whole readings are
/// judged per moment in a collection where the number of readings offered changes, since adding or leaving out
/// readings then changes the shares of the alternatives without any becoming better or worse.
fn worst(headline: &Headline, collections: &[String], figure: Figure) -> Option<Worst> {
    let candidates = collections.iter().filter_map(|collection| {
        let judged =
            if figure == Figure::Alternatives(Layer::Whole) && offers_another_number(headline, collection) {
                Figure::AlternativesPerMoment(Layer::Whole)
            } else {
                figure
            };
        let ways: &[Worsening] = match judged {
            Figure::BothOffered => &BY_LAYER,
            Figure::SharedKept => &BY_SHARED_LAYER,
            Figure::Order => &BY_SHARE,
            Figure::AlternativesPerMoment(Layer::Whole) => &BY_GROUP,
            Figure::AlternativesPerMoment(_) => &PER_MOMENT,
            _ => &BY_GROUP,
        };
        let values = headline.values(collection, judged)?;
        let before = values.before?;
        let changes: Vec<f64> =
            values.after.iter().zip(&before).map(|(after, before)| after - before).collect();
        let judged_ways = ways.iter().map(|(group, worsening)| (*group, worsening(&changes)));
        let (group, worse) =
            judged_ways.filter(|(_, worse)| worse.is_finite()).max_by(|a, b| a.1.total_cmp(&b.1))?;
        let is_per_moment = matches!(judged, Figure::AlternativesPerMoment(_));
        let is_rise = matches!(group, "unexplained" | "share");
        let change = if is_rise { worse } else { -worse };
        let weight = if is_per_moment && figure == Figure::Alternatives(Layer::Whole) {
            PER_MOMENT_SCALE
        } else {
            1.0
        };
        Some((worse * weight, Worst { collection: collection.clone(), group, change, is_per_moment }))
    });
    candidates.max_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, worst)| worst)
}

/// Reports whether the mean number of readings offered in the collection changes: whether the interval of its
/// change lies wholly on one side of zero.
fn offers_another_number(headline: &Headline, collection: &str) -> bool {
    let changes = headline.values(collection, Figure::MeanOffered).and_then(|values| values.changes);
    changes.and_then(|changes| changes.first().copied()).is_some_and(|c| c.low > 0.0 || c.high < 0.0)
}
