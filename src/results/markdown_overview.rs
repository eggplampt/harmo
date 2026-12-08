//! Renders the overview: what the engine does, how it is scored, and the headline figures of the run.

use super::markdown_accuracy::rate;
use super::markdown_table::{percent, share};
use super::record::ResultsRecord;
use super::set_names::{family, row_name};
use crate::bench::practical_counts::{KindCounts, by_category};
use crate::bench::report::{AUGMENTEDNET_REFERENCE, SetRecord};
use crate::bench::report_practical::mean_offered;
use crate::diagnose::summary::SetDiagnosis;

/// The positions in `FEATURES` of full and full eq; full has the same position among the agreement features.
const FULL: usize = 5;
const FULL_EQ: usize = 11;

/// Error groups named in the overview, with how they read in plain words.
const GROUP_NAMES: [(&str, &str); 7] = [
    ("key", "the key"),
    ("root", "the chord's root"),
    ("quality", "the kind of chord, such as major, minor or a seventh chord"),
    ("inversion", "which note of the chord is in the bass"),
    (
        "function",
        "whether a chord is read as applied to another chord of the key, as V/V is, or as a chord of the key itself",
    ),
    ("unproducible", "labels the engine cannot produce"),
    ("timing", "where a chord change falls"),
];

const INTRODUCTION: &str = "## Overview

harmo analyses the harmony of a piece of music. For each chord in a score, it names the key the music is in and the chord's Roman numeral in that key, as a music theorist does in a written analysis. It reads the score once from beginning to end, as a listener hears it, and where more than one reading fits, it offers the others beside the one it prefers.

To measure how well it does, its labels are compared with experts' analyses at every thirty-second note of each score, so each figure is a share of the music's duration. A label counts as right only when both its key and its Roman numeral match the expert's.
";

pub fn render_overview(record: &ResultsRecord) -> String {
    let find = |name: &str| record.accuracy.iter().find(|s| s.name == name);
    let mut points = Vec::new();
    points.extend(
        find("anet-test").zip(find("tune")).map(|(test, tune)| one_expert(&record.accuracy, test, tune)),
    );
    points
        .extend(find("anet-test").zip(find("tune")).and_then(|(test, tune)| in_practice(test, tune, record)));
    points.extend(find("agreement").and_then(two_experts));
    let tune = record.diagnoses.iter().find(|s| s.name == "tune");
    points.extend(shortfalls(tune, find("agreement")));
    format!("{INTRODUCTION}\n{}\n", points.join("\n"))
}

fn one_expert(sets: &[SetRecord], test: &SetRecord, tune: &SetRecord) -> String {
    format!(
        "- **Against one expert:** the engine's final reading, its answer once it has heard the whole piece, is right for {}% of the music in the {} test pieces. These are the pieces on which AugmentedNet, a neural network trained for the same task (Nápoles López, Gotham and Fujinaga 2021), reports its figures. {} On the other {} pieces, the `tune` set on which the engine is developed, it is right for {}%. Some of the remaining labels differ from the expert's only in how the same reading is written, and counting those as right too raises the two figures to {}% and {}%.",
        rate(test, FULL),
        test.pieces,
        beside_augmentednet(sets),
        tune.pieces,
        rate(tune, FULL),
        rate(test, FULL_EQ),
        rate(tune, FULL_EQ),
    )
}

/// Says how the labels sort into the four practical categories, for the final reading and for the best
/// of the readings offered, and gives the judges' estimate of what is wrong where there is one.
fn in_practice(test: &SetRecord, tune: &SetRecord, record: &ResultsRecord) -> Option<String> {
    let (on_test, on_tune) = (test.practical.as_ref()?, tune.practical.as_ref()?);
    let four = |kinds: &KindCounts, frames: u64| {
        let shares: Vec<String> = by_category(kinds).iter().map(|&count| share(count, frames)).collect();
        format!(
            "right for {}% of the music, right but written differently for {}%, a defensible alternative for {}% and unexplained for {}%",
            shares[0], shares[1], shares[2], shares[3]
        )
    };
    let estimate = record.judged.as_ref().map(|judged| format!(" {}", judged.sentence())).unwrap_or_default();
    Some(format!(
        "- **In practice:** a label that differs from the expert's is not always wrong. Sorting every label by how it stands against the experts, by rules taken from the textbooks ([How right the analysis is in practice](#how-right-the-analysis-is-in-practice)), the final reading on `tune` is {}; on the test pieces it is {}. Unexplained means that no rule accounts for the difference, which is a ceiling on what is wrong and not a count of errors. The engine offers {:.2} readings at each moment on average, and the best of them on `tune` is {}.{estimate}",
        four(&on_tune.any, on_tune.frames),
        four(&on_test.any, on_test.frames),
        mean_offered(on_tune),
        four(&on_tune.offered_best, on_tune.frames),
    ))
}

/// Says on how many of the collections with a published AugmentedNet figure the engine's full is higher.
fn beside_augmentednet(sets: &[SetRecord]) -> String {
    let compared: Vec<(&SetRecord, bool)> = family(sets, "anet-test", |s| &s.name)
        .into_iter()
        .filter_map(|set| {
            let (_, published) = AUGMENTEDNET_REFERENCE.iter().find(|(name, _)| *name == set.name)?;
            Some((set, *set.rates.get(FULL)? > published[FULL]))
        })
        .collect();
    let higher = compared.iter().filter(|(_, is_higher)| *is_higher).count();
    let lower: Vec<String> = compared.iter().filter(|(_, h)| !h).map(|(s, _)| row_name(&s.name)).collect();
    let except = if lower.is_empty() { String::new() } else { format!(": all but {}", listed(&lower)) };
    format!(
        "AugmentedNet publishes this figure for {} of the {} collections in the test pieces, and the engine's is higher on {higher} of them{except}.",
        compared.len(),
        family(sets, "anet-test", |s| &s.name).len() - 1
    )
}

fn two_experts(agreement: &SetRecord) -> Option<String> {
    let summary = agreement.agreement.as_ref()?;
    let gap = summary.gap_to_analysts().map_or(String::new(), |g| {
        format!(", {} points below the experts' agreement with each other", percent(g[FULL]))
    });
    Some(format!(
        "- **Against two experts:** experts do not always agree with each other. On the {} pieces that two experts have analysed, the two give the same label for {}% of the music. Where they agree, the engine's final reading gives the same label {}% of the time. If each expert independently gave the reading that most experts would give at some rate *p*, two experts would agree at about *p*², so a third expert would give the label the two agree on about {}% of the time. That is the rate expected of another expert, not a ceiling. Scored against one of the two, as in the other tables, the engine is right for {}% of the music in these pieces{gap}.",
        agreement.pieces,
        percent(summary.analyst_agreement[FULL]),
        percent(summary.consensus_rate[FULL]),
        percent(summary.target_consensus_rate[FULL]),
        rate(agreement, FULL),
    ))
}

fn shortfalls(tune: Option<&SetDiagnosis>, agreement: Option<&SetRecord>) -> Option<String> {
    let tune = tune?;
    let named = tune.groups.iter().filter_map(|(group, frames)| {
        let (_, name) = GROUP_NAMES.iter().find(|(g, _)| g == group)?;
        Some((*name, share(*frames, tune.frames)))
    });
    let largest: Vec<String> = named
        .take(3)
        .enumerate()
        .map(|(i, (name, share))| match i {
            0 => format!("{name} ({share}% of the music)"),
            _ => format!("{name} ({share}%)"),
        })
        .collect();
    let coverage = agreement.and_then(|a| a.agreement.as_ref()).map_or(String::new(), |summary| {
        format!(
            " On the music where two experts disagree, the engine offers both of their readings only {}% of the time.",
            percent(summary.disagreement_coverage[FULL])
        )
    });
    Some(format!(
        "- **Where it falls shortest:** on `tune`, the errors that lose the most are in {}.{coverage} [Where the errors are](#where-the-errors-are) breaks the errors down further.",
        listed(&largest)
    ))
}

/// Joins items as in prose: "a, b and c".
fn listed(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [only] => only.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}
