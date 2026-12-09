//! Prints `bench`'s default output: the figures that decide whether a change is kept, those that must not
//! get worse, and those given for information, each set's before and after with the change between them.

use super::bootstrap_ratio::{Values, paired_values, values};
use super::headline_collections::{print_collections, print_worst_collections};
use super::headline_figures::{Figure, Layer, PieceCounts, Ratio};
use super::headline_table::{Table, interval_cell, value_cells};
use super::offered_counts::misordered_where_other_acceptable;
use super::practical::CATEGORIES;
use super::report::RunRecord;
use super::runner::PieceResult;
use std::collections::HashMap;

pub const NOTE: &str = "Brackets give the 95% interval of a change, from resampling the pieces: \
if it stays on one side of zero, the change is unlikely to be chance.";
pub const DETAIL: &str = "Full detail: harmo bench --detail";

const BEST: &str =
    "Is a good reading offered? For each moment, the best group that any reading offered there falls in.";
const ALTERNATIVES: &str = "Are the offered readings good ones? Every reading offered beside the one ranked first, \
judged on its own, by group; and the mean number of readings offered at each moment.";
const BOTH: &str = "When experts disagree, are both views offered? Where two experts give different readings, \
the share of the music where the engine offers both.";
const LAYERS: &str = "Key alone and chord alone: measures 1 and 2, judging only the key, then only the chord. \
For the alternatives, the last lines count them per moment, since leaving out a reading changes the shares of the rest.";
const EARNED: &str = "Are extra readings earned? Per moment, the alternatives that are right, written differently \
or defensible, less twice the unexplained ones; a change that offers more readings must not lower it.";
const ORDER: &str = "Order: the share of the music where the engine lists an unexplained reading ahead of one \
that is right, written differently or defensible.";
const ORDER_PAIRED: &str = "Order, moment by moment: the share of the music where a run lists an unexplained reading \
ahead of one that is right, written differently or defensible, counting only the moments where the other run offers \
such a reading. A moment where only one run offers an acceptable reading does not count against the change.";
const ORDER_UNPAIRED: &str = "The run compared with does not record the order at each moment, so the order \
of every moment is compared, including those where only this run offers an acceptable reading.";
const ORDER_SHARE: &str = "Order, not paired by moment: the share of the music where the engine lists an unexplained \
reading ahead of one that is right, written differently or defensible.";
const SHARED: &str = "Where experts agree, is their reading kept? Where two experts give the same reading, the share \
of the music where a reading offered is right or written differently, for the whole reading, the key alone and the \
chord alone. Meant to become a check that the experts' shared reading is not lost.";
const SHARED_COLLECTIONS: &str =
    "Where experts agree, by collection: the collection that the change leaves worst off.";
const AT_TIME: &str =
    "Ranked first at the time: the reading ranked first two quarter notes after each moment, by group.";

/// The pieces evaluated now, the previous run's pieces by id, and the sets to report.
pub struct Headline<'a> {
    pub results: &'a [PieceResult],
    pub previous: HashMap<&'a str, PieceCounts<'a>>,
    /// The sets named on the command line, `tune` first, each with its collections.
    pub sets: Vec<(String, Vec<String>)>,
}

impl<'a> Headline<'a> {
    pub fn new(
        results: &'a [PieceResult],
        previous: Option<&'a RunRecord>,
        sets: Vec<(String, Vec<String>)>,
    ) -> Self {
        let records = previous.map_or(&[][..], |run| run.pieces.as_slice());
        let previous = records.iter().map(|p| (p.id.as_str(), PieceCounts::of_record(p))).collect();
        Headline { results, previous, sets }
    }

    /// Returns the figure's values over the set's pieces: before and after over the pieces of both runs
    /// where the previous run has the figure, and after alone otherwise.
    pub fn values(&self, set: &str, figure: Figure) -> Option<Values> {
        if figure == Figure::Order
            && let Some(values) = self.order_by_moment(set)
        {
            return Some(values);
        }
        let members = self.members(set);
        let now: Vec<(&str, Vec<Ratio>)> = members
            .filter_map(|r| Some((r.id.as_str(), figure.ratios(&PieceCounts::of_result(r))?)))
            .collect();
        let before = |id: &str| figure.ratios(self.previous.get(id)?);
        let paired: Vec<(Vec<Ratio>, Vec<Ratio>)> =
            now.iter().filter_map(|(id, after)| Some((after.clone(), before(id)?))).collect();
        if !paired.is_empty() {
            return paired_values(&paired);
        }
        let after: Vec<Vec<Ratio>> = now.into_iter().map(|(_, ratios)| ratios).collect();
        (!after.is_empty()).then(|| Values { before: None, after: values(&after), changes: None })
    }

    fn members(&self, set: &str) -> impl Iterator<Item = &'a PieceResult> {
        let set = set.to_string();
        self.results.iter().filter(move |r| set == "all" || r.sets.contains(&set))
    }

    /// Returns the order paired by moment over the set's pieces in both runs: before, the share where the
    /// previous run lists an unexplained reading ahead of an acceptable one and this run offers an acceptable
    /// reading; after, the same with the runs swapped. `None` where there is no previous run, or where it does
    /// not record the order at each moment for every piece of the set that it holds.
    fn order_by_moment(&self, set: &str) -> Option<Values> {
        let pair = |r: &PieceResult| -> Option<Option<(Vec<Ratio>, Vec<Ratio>)>> {
            let before = self.previous.get(r.id.as_str())?;
            let Some(before) = before.offered else {
                return Some(None);
            };
            let paired = misordered_where_other_acceptable(&r.offered, before);
            let frames = r.offered.frames;
            Some(paired.map(|(after, before)| {
                (vec![Ratio::percent(after, frames)], vec![Ratio::percent(before, frames)])
            }))
        };
        let pieces: Option<Vec<_>> = self.members(set).filter_map(pair).collect();
        paired_values(&pieces?)
    }

    /// Reports whether the previous run has the figure for any set, as runs saved before it was added do not.
    fn has_before(&self, figure: Figure) -> bool {
        self.sets.iter().any(|(set, _)| self.values(set, figure).is_some_and(|v| v.before.is_some()))
    }

    fn has_previous(&self) -> bool {
        !self.previous.is_empty()
    }
}

/// Prints the default output up to the figures given for information, which end with the cadences
/// where they are measured and then `DETAIL`.
pub fn print_headline(headline: &Headline) {
    if headline.has_previous() {
        println!("\n{NOTE}");
    }
    heading("Decides whether a change is kept");
    let groups: Vec<&str> = CATEGORIES.iter().map(|c| c.name()).collect();
    section(headline, BEST, &[(Figure::Best(Layer::Whole), &groups)]);
    let mean: &[&str] = &["readings offered"];
    section(
        headline,
        ALTERNATIVES,
        &[(Figure::Alternatives(Layer::Whole), &groups), (Figure::MeanOffered, mean)],
    );
    section(headline, BOTH, &[(Figure::BothOffered, &["key", "chord", "key and chord"])]);
    print_layers(headline, &groups);
    section(headline, EARNED, &[(Figure::Earned, &["whole", "key", "chord"])]);
    heading("Must not get worse");
    print_order(headline);
    if headline.has_previous() {
        print_collections(headline);
    }
    heading("For information only");
    section(headline, AT_TIME, &[(Figure::AtTime, &groups)]);
    section(headline, SHARED, &[(Figure::SharedKept, &["whole", "key", "chord"])]);
    if headline.has_before(Figure::SharedKept) {
        print_worst_collections(headline, SHARED_COLLECTIONS, &[("reading kept", Figure::SharedKept)]);
    }
}

/// Prints the order, paired by moment where the previous run allows it, with a note on each set where it does not.
fn print_order(headline: &Headline) {
    let unpaired: Vec<&str> = headline
        .sets
        .iter()
        .map(|(set, _)| set.as_str())
        .filter(|set| headline.order_by_moment(set).is_none())
        .collect();
    let is_paired = headline.has_previous() && unpaired.len() < headline.sets.len();
    section(headline, if is_paired { ORDER_PAIRED } else { ORDER }, &[(Figure::Order, &["share"])]);
    if headline.has_previous() && !unpaired.is_empty() {
        println!("\n{ORDER_UNPAIRED} ({})", unpaired.join(", "));
    }
}

/// Prints the order as a share of the music, not paired by moment, for `bench --detail`.
pub fn print_order_share(headline: &Headline) {
    section(headline, ORDER_SHARE, &[(Figure::OrderShare, &["share"])]);
}

fn heading(text: &str) {
    println!("\n{text}\n{}", "-".repeat(text.len()));
}

/// Prints a section's sentence, then a table for each set with the figures side by side.
fn section(headline: &Headline, sentence: &str, figures: &[(Figure, &[&str])]) {
    println!("\n{sentence}");
    for (set, _) in &headline.sets {
        let parts: Option<Vec<Values>> = figures.iter().map(|(f, _)| headline.values(set, *f)).collect();
        let Some(parts) = parts else {
            continue;
        };
        let columns = figures.iter().flat_map(|(_, names)| names.iter().map(|n| n.to_string())).collect();
        let mut table = Table::new(set, columns);
        add_rows(&mut table, &joined(figures, &parts));
        print!("\n{}", table.render());
    }
}

/// Prints measures 1 and 2 with each layer judged alone.
fn print_layers(headline: &Headline, groups: &[&str]) {
    println!("\n{LAYERS}");
    let figures = [
        ("best offered, key", Figure::Best(Layer::Key)),
        ("best offered, chord", Figure::Best(Layer::Chord)),
        ("alternatives, key", Figure::Alternatives(Layer::Key)),
        ("alternatives, chord", Figure::Alternatives(Layer::Chord)),
    ];
    for (set, _) in &headline.sets {
        let mut table = Table::new(set, groups.iter().map(|g| g.to_string()).collect());
        for (name, figure) in figures {
            let Some(values) = headline.values(set, figure) else {
                continue;
            };
            table.row(name, vec![]);
            add_rows(&mut table, &(values, decimals(figure)));
            let Figure::Alternatives(layer) = figure else {
                continue;
            };
            let per_moment = Figure::AlternativesPerMoment(layer);
            if let Some(values) = headline.values(set, per_moment) {
                add_labelled_rows(&mut table, "  per moment, ", &(values, decimals(per_moment)));
            }
        }
        print!("\n{}", table.render());
    }
}

/// Joins the values of figures shown side by side, with the decimals of each column.
fn joined(figures: &[(Figure, &[&str])], parts: &[Values]) -> (Values, Vec<usize>) {
    let before = parts.iter().map(|v| v.before.clone()).collect::<Option<Vec<_>>>().map(|b| b.concat());
    let changes = parts.iter().map(|v| v.changes.clone()).collect::<Option<Vec<_>>>().map(|c| c.concat());
    let after = parts.iter().flat_map(|v| v.after.clone()).collect();
    let decimals = figures
        .iter()
        .zip(parts)
        .flat_map(|((figure, _), v)| std::iter::repeat_n(decimals(*figure)[0], v.after.len()));
    (Values { before, after, changes }, decimals.collect())
}

/// Returns the number of decimals of each column of a figure.
fn decimals(figure: Figure) -> Vec<usize> {
    let decimals = match figure {
        Figure::AlternativesPerMoment(_) | Figure::Earned => 4,
        Figure::MeanOffered => 2,
        _ => 1,
    };
    vec![decimals; 4]
}

fn add_rows(table: &mut Table, values: &(Values, Vec<usize>)) {
    add_labelled_rows(table, "  ", values);
}

/// The decimals added to every change and its interval, from `HARMO_EXTRA_DECIMALS`, so that an interval
/// whose bound rounds to zero can be read on its side of zero.
fn extra_decimals() -> usize {
    std::env::var("HARMO_EXTRA_DECIMALS").ok().and_then(|value| value.parse().ok()).unwrap_or(0)
}

/// Adds the rows before, after and change, each label after `prefix`.
fn add_labelled_rows(table: &mut Table, prefix: &str, (values, decimals): &(Values, Vec<usize>)) {
    if let Some(before) = &values.before {
        table.row(&format!("{prefix}before"), value_cells(before, decimals));
    }
    table.row(&format!("{prefix}after"), value_cells(&values.after, decimals));
    if let Some(changes) = &values.changes {
        let extra = extra_decimals();
        let cells =
            changes.iter().zip(decimals).map(|(change, &d)| interval_cell(change, d + extra)).collect();
        table.row(&format!("{prefix}change"), cells);
    }
}
