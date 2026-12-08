//! Counts a judge's verdicts by the source of each reading.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// What the key records of one item of the sheet.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct KeyEntry {
    pub id: usize,
    pub source: String,
    pub piece: String,
    pub place: String,
    pub quarters: f64,
    /// The reading the judge was shown.
    pub judged: String,
    /// Each analyst's label where the span begins.
    pub analysts: Vec<String>,
}

/// One verdict of a judge.
#[derive(Clone, Debug, Deserialize)]
pub struct Verdict {
    pub id: usize,
    pub verdict: String,
}

/// The readings of one source that a judge accepted, out of those judged.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Accepted {
    pub accepted: usize,
    pub judged: usize,
}

/// Counts the accepted readings of each source. Items without a verdict are left out.
pub fn tally(key: &[KeyEntry], verdicts: &[Verdict]) -> BTreeMap<String, Accepted> {
    let mut counts: BTreeMap<String, Accepted> = BTreeMap::new();
    for entry in key {
        let Some(verdict) = verdicts.iter().find(|v| v.id == entry.id) else {
            continue;
        };
        let count = counts.entry(entry.source.clone()).or_default();
        count.judged += 1;
        count.accepted += (verdict.verdict == "accept") as usize;
    }
    counts
}

/// Returns on how many items two judges give the same verdict, and how many items both judged.
pub fn agreement(first: &[Verdict], second: &[Verdict]) -> (usize, usize) {
    let pairs =
        first.iter().filter_map(|a| second.iter().find(|b| b.id == a.id).map(|b| a.verdict == b.verdict));
    pairs.fold((0, 0), |(same, both), is_same| (same + is_same as usize, both + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: usize, source: &str) -> KeyEntry {
        KeyEntry {
            id,
            source: source.into(),
            piece: String::new(),
            place: String::new(),
            quarters: 1.0,
            judged: String::new(),
            analysts: vec![],
        }
    }

    fn verdict(id: usize, verdict: &str) -> Verdict {
        Verdict { id, verdict: verdict.into() }
    }

    #[test]
    fn counts_accepted_readings_by_source() {
        let key = [entry(1, "engine"), entry(2, "engine"), entry(3, "misplaced")];
        let verdicts = [verdict(1, "accept"), verdict(2, "reject"), verdict(3, "reject")];
        assert_eq!(tally(&key, &verdicts)["engine"], Accepted { accepted: 1, judged: 2 });
    }

    #[test]
    fn leaves_out_items_without_a_verdict() {
        assert_eq!(tally(&[entry(1, "engine")], &[]).len(), 0);
    }

    #[test]
    fn two_judges_agree_where_their_verdicts_are_the_same() {
        let first = [verdict(1, "accept"), verdict(2, "reject")];
        assert_eq!(agreement(&first, &[verdict(1, "accept"), verdict(2, "accept")]), (1, 2));
    }
}
