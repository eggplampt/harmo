//! Gathers the numbers that RESULTS.md states, and checks that the data still supports each sentence whose
//! wording depends on them.

use super::record::ResultsRecord;
use super::set_names::{family, row_name};
use crate::bench::closure_intervals::{Figure, Reading};
use crate::bench::practical_counts::{KindCounts, by_category};
use crate::bench::report::{AUGMENTEDNET_REFERENCE, SetRecord};
use crate::bench::report_practical::{STANDARD_DELAY, mean_offered};

/// The positions of full and of the chord among the features.
const FULL: usize = 5;
const CHORD: usize = 6;

/// The share of the extra readings offered that "about half" may describe.
const ABOUT_HALF: (f64, f64) = (40.0, 60.0);

/// Every number RESULTS.md states, as percentages, and those that its wording rests on.
#[derive(Clone, Debug, PartialEq)]
pub struct Figures {
    /// The four categories on `tune` of the final reading, the reading at the time and the best of the
    /// readings still offered two bars later.
    pub rows: [[f64; 4]; 3],
    /// The readings offered of each moment on `tune`, on average: two quarter notes after it, and two bars
    /// after it.
    pub early_offered: f64,
    pub settled_offered: f64,
    pub tune_pieces: usize,
    pub test_pieces: usize,
    pub test_right: f64,
    pub test_unexplained: f64,
    pub judged_places: usize,
    pub judged_wrong: f64,
    pub judged_stricter: f64,
    pub agreement_pieces: usize,
    pub experts_agree: f64,
    pub engine_matches_expert: f64,
    /// The F1 of cadences of any type in the final reading, on the MPS and BPS pieces of `tune`.
    pub cadences_mps: f64,
    pub cadences_bps: f64,
    /// Exact match of the full label on the test pieces, and each collection beside AugmentedNet's figure.
    pub test_exact: f64,
    pub comparison: Vec<(String, f64, Option<f64>)>,
    pub published: usize,
    pub higher_than_published: usize,
    /// The group of differences from the main expert on `tune` that covers the most music.
    pub largest_group: String,
    /// The share of key differences on `tune` in which the engine's key is closely related to the expert's.
    pub key_related: f64,
    /// The unexplained share of the readings offered after the first, on `tune`.
    pub alternatives_unexplained: f64,
    /// Exact match of the chord on `tune`, beside which the cadence figures are called harder.
    pub tune_chord: f64,
}

/// Formats a percentage as a whole number.
pub fn whole(percent: f64) -> String {
    format!("{percent:.0}")
}

fn shares(kinds: &KindCounts, frames: u64) -> [f64; 4] {
    by_category(kinds).map(|count| 100.0 * count as f64 / frames.max(1) as f64)
}

impl Figures {
    /// Gathers the figures from a run, or says which one is missing.
    pub fn gather(record: &ResultsRecord) -> Result<Figures, String> {
        let find = |name: &str| {
            record.accuracy.iter().find(|s| s.name == name).ok_or(format!("RESULTS.md needs the set {name}"))
        };
        let practical =
            |set: &SetRecord| set.practical.clone().ok_or(format!("{} has no categories", set.name));
        let (tune, test, agreement) = (find("tune")?, find("anet-test")?, find("agreement")?);
        let (on_tune, on_test) = (practical(tune)?, practical(test)?);
        let judged = record.judged.as_ref().ok_or("RESULTS.md needs the judged estimate")?;
        let summary = agreement.agreement.as_ref().ok_or("agreement has no agreement figures")?;
        let gap = summary.gap_to_analysts().ok_or("agreement has no gap to the experts")?;
        let diagnosis =
            record.diagnoses.iter().find(|d| d.name == "tune").ok_or("RESULTS.md needs tune diagnosed")?;
        let cadences = |corpus: &str| {
            record
                .closure
                .iter()
                .filter(|t| t.split == "tune" && t.corpus == corpus)
                .flat_map(|t| &t.rows)
                .find(|r| r.figure == Figure::AnyType && r.reading == Reading::Top)
                .map(|r| r.rates[2].change)
                .ok_or(format!("RESULTS.md needs the cadences of {corpus} in tune"))
        };
        let rate = |set: &SetRecord, index: usize| {
            set.rates.get(index).map(|r| 100.0 * r).ok_or(format!("{} has no feature {index}", set.name))
        };
        let mut comparison = Vec::new();
        for set in
            family(&record.accuracy, "anet-test", |s| &s.name).into_iter().filter(|s| s.name != "anet-test")
        {
            let published = AUGMENTEDNET_REFERENCE.iter().find(|(name, _)| *name == set.name);
            comparison.push((row_name(&set.name), rate(set, FULL)?, published.map(|(_, r)| 100.0 * r[FULL])));
        }
        let published: Vec<_> = comparison.iter().filter_map(|(_, e, p)| p.map(|p| (*e, p))).collect();
        let key_frames: u64 =
            diagnosis.kinds.iter().filter(|(_, k)| k.group == "key").map(|(_, k)| k.frames).sum();
        let unrelated: u64 = diagnosis
            .kinds
            .iter()
            .filter(|(name, k)| k.group == "key" && name.starts_with("key: other"))
            .map(|(_, k)| k.frames)
            .sum();
        let largest = diagnosis.groups.iter().filter(|(g, _)| g != "disagreement").max_by_key(|(_, f)| *f);
        let settled = tune.offered.as_ref().ok_or("tune has no settled offers")?;
        let alternatives: u64 = settled.alternatives.whole.iter().sum();
        let test_shares = shares(&on_test.any, on_test.frames);
        Ok(Figures {
            rows: [
                shares(&on_tune.any, on_tune.frames),
                shares(&on_tune.at_time[STANDARD_DELAY], on_tune.frames),
                settled.best.whole.map(|count| 100.0 * count as f64 / settled.frames.max(1) as f64),
            ],
            early_offered: mean_offered(&on_tune),
            settled_offered: settled.readings as f64 / settled.frames.max(1) as f64,
            tune_pieces: tune.pieces,
            test_pieces: test.pieces,
            test_right: test_shares[0],
            test_unexplained: test_shares[3],
            judged_places: judged.places,
            judged_wrong: judged.wrong,
            judged_stricter: judged.stricter_wrong,
            agreement_pieces: agreement.pieces,
            experts_agree: 100.0 * summary.analyst_agreement[FULL],
            engine_matches_expert: 100.0 * (summary.analyst_agreement[FULL] - gap[FULL]),
            cadences_mps: cadences("MPS")?,
            cadences_bps: cadences("BPS")?,
            test_exact: rate(test, FULL)?,
            published: published.len(),
            higher_than_published: published.iter().filter(|(e, p)| e > p).count(),
            comparison,
            largest_group: largest.map_or(String::new(), |(g, _)| g.clone()),
            key_related: 100.0 * (key_frames - unrelated) as f64 / key_frames.max(1) as f64,
            alternatives_unexplained: 100.0 * settled.alternatives.whole[3] as f64
                / alternatives.max(1) as f64,
            tune_chord: rate(tune, CHORD)?,
        })
    }

    /// Names the number of readings offered two quarter notes on, on average, as the text gives it.
    pub fn early_offered_word(&self) -> &'static str {
        match self.early_offered.round() as u32 {
            2 => "two",
            3 => "three",
            _ => "four",
        }
    }

    /// Gives the number of readings still offered two bars on, on average, to one decimal place.
    pub fn settled_offered_text(&self) -> String {
        format!("{:.1}", self.settled_offered)
    }

    /// Checks every sentence of RESULTS.md whose wording depends on the figures, and names those the figures
    /// no longer support.
    pub fn check(&self) -> Result<(), String> {
        let [main, now, _] = self.rows;
        let claims = [
            (
                self.largest_group == "key",
                "\"Keys cause the most differences\": the largest group is not the key",
            ),
            (
                self.key_related > 50.0,
                "\"mostly by choosing a closely related key\": half or more of key differences are unrelated keys",
            ),
            (
                (ABOUT_HALF.0..=ABOUT_HALF.1).contains(&self.alternatives_unexplained),
                "\"About half of the extra readings it offers are unexplained\": the share is not near half",
            ),
            (
                now[0] < main[0],
                "\"less accurate while listening\": the reading at the time is right as often as the final reading",
            ),
            (
                self.experts_agree > self.engine_matches_expert,
                "\"Two experts agree with each other more than the engine agrees with either\": they do not",
            ),
            (
                self.cadences_mps < self.tune_chord && self.cadences_bps < self.tune_chord,
                "\"Cadences are harder than chords\": a cadence F1 is not below the chord accuracy",
            ),
            (
                (2.0..4.5).contains(&self.early_offered),
                "\"it offers about N readings of a moment\": the mean offered is not near two, three or four",
            ),
            (
                self.settled_offered < self.early_offered - 0.5,
                "\"It drops most of its alternatives within two bars\": it keeps about as many as it offered",
            ),
            (
                self.published > 0,
                "\"higher than AugmentedNet on N of the M collections\": no published figures",
            ),
        ];
        let failed: Vec<&str> = claims.iter().filter(|(holds, _)| !holds).map(|(_, why)| *why).collect();
        if failed.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "RESULTS.md would state what the figures no longer support:\n- {}",
                failed.join("\n- ")
            ))
        }
    }
}
