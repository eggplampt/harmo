//! Renders the overview: what the engine does, how it is scored, and the headline figures of the run.

use super::markdown_accuracy::rate;
use super::markdown_table::{percent, share};
use super::record::ResultsRecord;
use super::set_names::{family, row_name};
use crate::bench::practical::Kind;
use crate::bench::practical_counts::{KindCounts, by_category};
use crate::bench::report::{AUGMENTEDNET_REFERENCE, SetRecord};
use crate::bench::report_practical::{STANDARD_DELAY, mean_offered};

/// The position in `FEATURES` of full, which has the same position among the agreement features.
const FULL: usize = 5;

const INTRODUCTION: &str = "## Overview

harmo analyses the harmony of a piece of music. For each chord in a score, it names the key the music is in and the chord's Roman numeral in that key, as a music theorist does in a written analysis. It reads the score once from beginning to end, as a listener hears it, and where more than one reading fits, it offers the others beside the one it prefers.

Its labels are compared with experts' analyses at every thirty-second note of each score, so each figure is a share of the music's duration. A label that differs from an expert's is not always wrong, so every label is sorted into four categories: **right** (an expert gives exactly this label), **written differently** (the expert's reading, written another way), **defensible** (a difference that the textbooks leave open) and **unexplained** (a difference that no rule accounts for). [How to read this](#how-to-read-this) defines them.
";

pub fn render_overview(record: &ResultsRecord) -> String {
    let find = |name: &str| record.accuracy.iter().find(|s| s.name == name);
    let mut points = Vec::new();
    if let (Some(test), Some(tune)) = (find("anet-test"), find("tune")) {
        points.extend(final_reading(test, tune, record));
        points.extend(offered_and_at_the_time(tune));
        points.extend(find("agreement").and_then(two_experts));
        points.push(published(&record.accuracy, test));
        points.extend(shortfalls(tune));
    }
    format!("{INTRODUCTION}\n{}\n", points.join("\n"))
}

/// Formats the four categories of a reading as a phrase.
fn four(kinds: &KindCounts, frames: u64) -> String {
    let shares: Vec<String> = by_category(kinds).iter().map(|&count| share(count, frames)).collect();
    format!(
        "right for {}% of the music, written differently for {}%, defensible for {}% and unexplained for {}%",
        shares[0], shares[1], shares[2], shares[3]
    )
}

/// Gives the four categories of the final reading on `tune` and on the test pieces, and the judges' estimate
/// of what is wrong where there is one.
fn final_reading(test: &SetRecord, tune: &SetRecord, record: &ResultsRecord) -> Option<String> {
    let (on_test, on_tune) = (test.practical.as_ref()?, tune.practical.as_ref()?);
    let estimate = record.judged.as_ref().map(|judged| format!(" {}", judged.sentence())).unwrap_or_default();
    Some(format!(
        "- **The final reading:** on `tune`, the {} pieces the engine is developed on, it is {}. On the {} test pieces, which it is not developed on, it is {}. Unexplained is a ceiling on what is wrong, not a count of errors.{estimate}",
        tune.pieces,
        four(&on_tune.any, on_tune.frames),
        test.pieces,
        four(&on_test.any, on_test.frames),
    ))
}

/// Gives the best of the readings offered and the reading at the time on `tune`.
fn offered_and_at_the_time(tune: &SetRecord) -> Option<String> {
    let counts = tune.practical.as_ref()?;
    let alternatives: u64 = counts.alternatives.iter().sum();
    let at_time = by_category(&counts.at_time[STANDARD_DELAY]);
    Some(format!(
        "- **The readings offered and the reading at the time:** on `tune` the engine offers {:.2} readings at each moment on average, and the best of them is {}. Of the readings offered beyond the first, {}% are themselves unexplained. Two quarter notes after each moment, before it knows what follows, its reading is right for {}% of the music and unexplained for {}%.",
        mean_offered(counts),
        four(&counts.offered_best, counts.frames),
        share(by_category(&counts.alternatives)[3], alternatives),
        share(at_time[0], counts.frames),
        share(at_time[3], counts.frames),
    ))
}

/// Says how often the experts agree with each other, how the second expert fares under the same rules beside
/// the final reading, and how often both experts' readings are offered where they disagree.
fn two_experts(agreement: &SetRecord) -> Option<String> {
    let summary = agreement.agreement.as_ref()?;
    let peer = agreement.practical.as_ref().filter(|p| p.peer_frames > 0).map_or(String::new(), |p| {
        format!(
            " Judged by the same rules against the main expert, the second expert's labels are unexplained for {}% of the music, and the final reading's for {}%.",
            share(by_category(&p.peer)[3], p.peer_frames),
            share(by_category(&p.main)[3], p.frames),
        )
    });
    Some(format!(
        "- **Two experts:** experts do not always agree with each other. On the {} pieces that two experts have analysed, the two give exactly the same label for {}% of the music.{peer} Where they disagree, the engine offers both of their readings {}% of the time.",
        agreement.pieces,
        percent(summary.analyst_agreement[FULL]),
        percent(summary.disagreement_coverage[FULL]),
    ))
}

/// Gives the figure that AugmentedNet reports, exact match against one expert, and how the engine compares.
fn published(sets: &[SetRecord], test: &SetRecord) -> String {
    format!(
        "- **Beside a published system:** scored as AugmentedNet, a neural network trained for the same task (Nápoles López, Gotham and Fujinaga 2021), reports its figures, by exact match against one expert with a single reading, the final reading is right for {}% of the music in the test pieces. {} [For comparison with published systems](#for-comparison-with-published-systems) gives the figures.",
        rate(test, FULL),
        beside_augmentednet(sets),
    )
}

/// Says how the unexplained share of the final reading on `tune` divides between the key and the chord.
fn shortfalls(tune: &SetRecord) -> Option<String> {
    let counts = tune.practical.as_ref()?;
    let part = |kind: Kind| share(counts.any[kind.index()], counts.frames);
    Some(format!(
        "- **Where it falls shortest:** on `tune`, the chord alone is unexplained in {}% of the music, the key alone in {}%, and both in {}%. [Where the errors are](#where-the-errors-are) breaks every difference from the main expert down further.",
        part(Kind::UnexplainedChord),
        part(Kind::UnexplainedKey),
        part(Kind::UnexplainedKeyAndChord),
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

/// Joins items as in prose: "a, b and c".
fn listed(items: &[String]) -> String {
    match items {
        [] => String::new(),
        [only] => only.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}
