//! How two bench runs differ apart from the engine: their settings, weights, parameters, sets and pieces, and
//! which of those differences change what the checks judge, so that the runs cannot be compared.

use super::report::RunRecord;
use std::collections::{BTreeMap, BTreeSet};

/// The settings that change how the readings offered are judged rather than what the engine offers: when they are
/// judged after each moment, and the equivalences that decide when a label is written differently.
const JUDGING_SETTINGS: &[&str] =
    &["settled_lag", "timing_tolerance", "detail_limit", "pivot_limit", "verdict_scheme"];
/// The prefix of the settings that name an equivalence left out. A run that leaves none out records none of them.
const WITHOUT_EQUIVALENCE: &str = "without_equivalence_";
/// The most piece ids printed where the pieces of two runs differ.
const PIECES_NAMED: usize = 5;

/// A value that two runs record differently, or that only one of them records.
#[derive(Clone, Debug, PartialEq)]
pub struct Difference {
    pub name: String,
    pub before: Option<f64>,
    pub after: Option<f64>,
}

impl Difference {
    /// Reports whether the difference changes what the checks judge: a judging setting that both runs record with
    /// different values, or an equivalence left out in one run only.
    pub fn changes_judging(&self) -> bool {
        let is_known = self.before.is_some() && self.after.is_some();
        self.name.starts_with(WITHOUT_EQUIVALENCE)
            || (is_known && JUDGING_SETTINGS.contains(&self.name.as_str()))
    }

    /// Writes the difference as `name: VALUE before, VALUE now`.
    pub fn text(&self) -> String {
        let value = |v: Option<f64>| v.map_or("not recorded".to_string(), |v| v.to_string());
        format!("{}: {} before, {} now", self.name, value(self.before), value(self.after))
    }
}

/// Returns the names whose values differ between two maps, or that only one holds, in order of name.
/// A setting that names an equivalence left out counts as 0 where it is not recorded.
pub fn differences<V: Copy + Into<f64>>(
    before: &BTreeMap<String, V>,
    after: &BTreeMap<String, V>,
) -> Vec<Difference> {
    let names: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    let value = |map: &BTreeMap<String, V>, name: &str| {
        let recorded = map.get(name).map(|v| (*v).into());
        recorded.or_else(|| name.starts_with(WITHOUT_EQUIVALENCE).then_some(0.0))
    };
    names
        .into_iter()
        .map(|name| Difference { name: name.clone(), before: value(before, name), after: value(after, name) })
        .filter(|d| d.before != d.after)
        .collect()
}

/// What this run was made with, to compare with a saved run.
pub struct ThisRun<'a> {
    pub settings: &'a BTreeMap<String, f64>,
    pub weights: &'a BTreeMap<String, f32>,
    pub params: &'a BTreeMap<String, f64>,
    /// The sets evaluated, as expanded from the command line.
    pub sets: &'a [String],
    pub pieces: Vec<&'a str>,
}

/// How a previous run differs from this one apart from the engine's code.
pub struct RunComparison {
    pub settings: Vec<Difference>,
    pub weights: Vec<Difference>,
    pub params: Vec<Difference>,
    /// The sets evaluated before and now, where they differ.
    pub sets: Option<(Vec<String>, Vec<String>)>,
    /// The pieces evaluated now that the previous run lacks.
    pub new_pieces: Vec<String>,
    /// How many pieces of the previous run are not evaluated now.
    pub dropped_pieces: usize,
}

impl RunComparison {
    pub fn new(previous: &RunRecord, now: &ThisRun) -> RunComparison {
        let before_sets: Vec<String> =
            previous.sets.iter().map(|s| s.name.clone()).filter(|n| n != "all").collect();
        let now_sets: BTreeSet<&String> = now.sets.iter().collect();
        let sets = (before_sets.iter().collect::<BTreeSet<_>>() != now_sets)
            .then(|| (before_sets, now.sets.to_vec()));
        let before_pieces: BTreeSet<&str> = previous.pieces.iter().map(|p| p.id.as_str()).collect();
        let now_pieces: BTreeSet<&str> = now.pieces.iter().copied().collect();
        RunComparison {
            settings: differences(&previous.settings, now.settings),
            weights: differences(&previous.weights, now.weights),
            params: differences(&previous.params, now.params),
            sets,
            new_pieces: now_pieces.difference(&before_pieces).map(|id| id.to_string()).collect(),
            dropped_pieces: before_pieces.difference(&now_pieces).count(),
        }
    }

    /// Returns why the checks cannot judge this run against the previous one: each judging setting that differs,
    /// and the pieces evaluated now that the previous run lacks, over which no change can be measured.
    pub fn reasons_not_comparable(&self) -> Vec<String> {
        let settings = self.settings.iter().filter(|d| d.changes_judging()).map(|d| d.text());
        let pieces = (!self.new_pieces.is_empty())
            .then(|| format!("{} pieces evaluated now are not in the previous run", self.new_pieces.len()));
        settings.chain(pieces).collect()
    }

    /// Returns a line for each difference, those that change what is judged marked as such.
    pub fn lines(&self) -> Vec<String> {
        let mut lines: Vec<String> = self
            .settings
            .iter()
            .map(|d| {
                let mark = if d.changes_judging() { " (changes what is judged)" } else { "" };
                format!("setting {}{mark}", d.text())
            })
            .collect();
        lines.extend(self.weights.iter().map(|d| format!("weight {}", d.text())));
        lines.extend(self.params.iter().map(|d| format!("parameter {}", d.text())));
        if let Some((before, now)) = &self.sets {
            lines.push(format!("sets: {} before, {} now", before.join(" "), now.join(" ")));
        }
        if !self.new_pieces.is_empty() {
            let named: Vec<&str> = self.new_pieces.iter().take(PIECES_NAMED).map(String::as_str).collect();
            let more = if self.new_pieces.len() > PIECES_NAMED { ", ..." } else { "" };
            let count = self.new_pieces.len();
            lines.push(format!(
                "{count} pieces not in the previous run (changes what is judged): {}{more}",
                named.join(", ")
            ));
        }
        if self.dropped_pieces > 0 {
            lines.push(format!("{} pieces of the previous run are not evaluated now", self.dropped_pieces));
        }
        lines
    }
}

/// Prints which run this one is compared with, and every way in which the two differ apart from the engine.
pub fn print_comparison(path: &str, previous: &RunRecord, comparison: &RunComparison) {
    let lines = comparison.lines();
    let ending =
        if lines.is_empty() { ", made with the same settings, sets and pieces" } else { ", which differs:" };
    println!("compared with {path} ({}){ending}", previous.label);
    for line in lines {
        println!("  {line}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map(entries: &[(&str, f64)]) -> BTreeMap<String, f64> {
        entries.iter().map(|(name, value)| (name.to_string(), *value)).collect()
    }

    fn run(settings: &[(&str, f64)], pieces: &[&str]) -> RunRecord {
        let pieces =
            pieces.iter().map(|id| serde_json::json!({"id": id, "frames": 1, "seconds": 0.0})).collect();
        let json = serde_json::json!({"label": "before", "timestamp": 0, "seconds": 0.0, "settings": map(settings),
            "weights": {}, "sets": [], "pieces": serde_json::Value::Array(pieces)});
        serde_json::from_value(json).unwrap()
    }

    fn compared(
        before: &RunRecord,
        settings: &BTreeMap<String, f64>,
        pieces: &[&'static str],
    ) -> RunComparison {
        let empty_weights = BTreeMap::new();
        let empty_params = BTreeMap::new();
        let now = ThisRun {
            settings,
            weights: &empty_weights,
            params: &empty_params,
            sets: &[],
            pieces: pieces.to_vec(),
        };
        RunComparison::new(before, &now)
    }

    #[test]
    fn a_different_settled_lag_makes_runs_not_comparable() {
        let before = run(&[("settled_lag", 2.0)], &["a"]);
        let comparison = compared(&before, &map(&[("settled_lag", 8.0)]), &["a"]);
        assert_eq!(comparison.reasons_not_comparable(), vec!["settled_lag: 2 before, 8 now"]);
    }

    #[test]
    fn a_different_engine_setting_is_listed_but_leaves_runs_comparable() {
        let before = run(&[("beam", 8.0)], &["a"]);
        let comparison = compared(&before, &map(&[("beam", 12.0)]), &["a"]);
        assert!(comparison.reasons_not_comparable().is_empty() && comparison.settings.len() == 1);
    }

    #[test]
    fn an_equivalence_left_out_in_one_run_makes_runs_not_comparable() {
        let before = run(&[], &["a"]);
        let comparison = compared(&before, &map(&[("without_equivalence_bass", 1.0)]), &["a"]);
        assert_eq!(comparison.reasons_not_comparable().len(), 1);
    }

    #[test]
    fn a_judging_setting_the_previous_run_did_not_record_is_listed_but_not_judged_a_difference() {
        let before = run(&[], &["a"]);
        let comparison = compared(&before, &map(&[("pivot_limit", 8.0)]), &["a"]);
        assert!(comparison.reasons_not_comparable().is_empty() && comparison.lines().len() == 1);
    }

    #[test]
    fn pieces_the_previous_run_lacks_make_runs_not_comparable() {
        let before = run(&[], &["a"]);
        let comparison = compared(&before, &map(&[]), &["a", "b"]);
        assert_eq!(comparison.reasons_not_comparable().len(), 1);
    }

    #[test]
    fn pieces_only_the_previous_run_holds_leave_runs_comparable() {
        let before = run(&[], &["a", "b"]);
        let comparison = compared(&before, &map(&[]), &["a"]);
        assert!(comparison.reasons_not_comparable().is_empty() && comparison.dropped_pieces == 1);
    }

    #[test]
    fn runs_made_alike_print_no_difference() {
        let before = run(&[("settled_lag", 8.0)], &["a"]);
        assert!(compared(&before, &map(&[("settled_lag", 8.0)]), &["a"]).lines().is_empty());
    }
}
