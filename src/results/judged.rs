//! The estimate of how much of the music is wrong, from the judged sample of practical verdicts.
//!
//! `tools/practical/estimate.py` computes it from the judges' verdicts and writes it to a file,
//! which `harmo results` reads. It is an estimate by judges and not a measurement of the run.

use serde::Deserialize;
use std::path::Path;

/// Where `tools/practical/estimate.py` writes the estimate.
pub const ESTIMATE_PATH: &str = "tools/practical/estimate.json";

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct JudgedEstimate {
    /// The set that the sample was drawn from.
    pub set: String,
    /// The places judged and the verdicts given on them.
    pub places: usize,
    pub judgements: usize,
    /// The share of the set's music that the judges call wrong, in percent, with its 95% interval.
    pub wrong: f64,
    pub low: f64,
    pub high: f64,
    /// Among the places that earlier surveys had judged and the same judges judged again:
    /// how many those surveys called wrong, and how many of these the judges also called wrong.
    pub earlier_wrong: usize,
    pub confirmed: usize,
    /// The estimate scaled to the earlier surveys' standard: `wrong` times `earlier_wrong` over `confirmed`.
    pub stricter_wrong: f64,
}

/// Reads the estimate, or returns `None` where the file is missing or does not parse.
pub fn load(path: &Path) -> Option<JudgedEstimate> {
    serde_json::from_str(&std::fs::read_to_string(path).ok()?).ok()
}

impl JudgedEstimate {
    /// Returns the sentences that state the estimate, with what it rests on.
    pub fn sentence(&self) -> String {
        format!(
            "**Estimated wrong: {:.1}% [{:.1}, {:.1}]** of the final reading's labels on `{}`, from a judged sample of {} places (AI judges reading each place in the score as a musician would; an estimate, not a measurement). The same judges called wrong {} of {} places that this project's earlier surveys had called wrong, and were milder mostly about which note is the bass. By those surveys' stricter standard the estimate is about {:.0}%.",
            self.wrong,
            self.low,
            self.high,
            self.set,
            self.places,
            self.confirmed,
            self.earlier_wrong,
            self.stricter_wrong,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn estimate() -> JudgedEstimate {
        JudgedEstimate {
            set: "tune".to_string(),
            places: 96,
            judgements: 192,
            wrong: 2.94,
            low: 0.9,
            high: 5.4,
            earlier_wrong: 17,
            confirmed: 8,
            stricter_wrong: 6.2,
        }
    }

    #[test]
    fn states_the_estimate_with_its_interval() {
        assert!(estimate().sentence().contains("Estimated wrong: 2.9% [0.9, 5.4]"));
    }

    #[test]
    fn states_the_stricter_standard() {
        assert!(estimate().sentence().contains("about 6%"));
    }

    #[test]
    fn a_missing_file_gives_no_estimate() {
        assert_eq!(load(Path::new("no-such-file.json")), None);
    }
}
