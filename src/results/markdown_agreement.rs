//! Renders the expert-agreement section: full tables for the sets that hold two analyses
//! for every piece, and a compact table for every other set with such pieces.

use super::markdown_agreement_compact::render_compact;
use super::markdown_blocks::{named, subsection};
use super::markdown_table::{percent, table};
use super::set_names::row_name;
use crate::bench::layer_coverage::LAYERS;
use crate::bench::metrics::AgreementSummary;
use crate::bench::report::{SetRecord, agreement_features};

/// Sets given the full tables, because they are the ones that hold two analyses for every piece.
const LEADING_SETS: [&str; 2] = ["agreement", "agreement-tune"];

const INTRODUCTION: &str = "## Agreement with two experts

These sets include pieces with two expert analyses. `agreement` holds the 150 When in Rome pieces with two or more: 100 Bach chorales and the Mozart piano sonatas. `agreement-tune` leaves out those in the test split. TAVERN's two analyses per piece count under `tune-tavern` and `anet-test-tavern`, but not under `agreement`. Every other set listed here mixes such pieces with others, and its figures cover only the pieces with two analyses.

Each row is a percentage of frames.
- **Where the analysts agree,** the target is for the top reading to match them as often as a third expert would. If each expert matched an ideal analysis at rate *p*, two experts would agree at about *p*², and a third would match their consensus at about *p*, so the target is the square root of the analysts' agreement rate.
- **The reading held at the moment** is the one behind **key now** and **full now**: the reading that the best hypothesis of the beam two quarter notes later gives the moment. The top reading is traced back from the end of the piece, so it may have been revised since; the target applies to it.
- **Where they disagree,** the measure is how often both readings are among those the engine offers. How often the top reading matches either analyst is given beside it.
- **Offered by layer** lists keys and chords offered on their own rather than as parts of whole readings. A key's or chord's **shortfall** is the best score in the beam two quarter notes later minus the best score of a hypothesis holding it. Up to four keys and, separately, up to four chords are offered, those whose shortfall is within the key or chord offer margin, smallest first. A chord here is its root, quality and inversion, as in the chord column. The full row pairs each offered key with each offered chord and offers up to four of these numerals, ranked by the sum of the two shortfalls, each with the tonicization of the best hypothesis holding that key and chord. Both offered is a share of the frames where the analysts differ in that layer, and **per frame** is how many keys, chords or numerals are offered on average.
- **Full eq** counts two labels that are notational equivalents of each other as the same, for the analysts as for the engine. Its rows for where the analysts agree and disagree therefore cover different frames from the full column's: analysts whose labels are equivalents count as agreeing.

`agreement` and `agreement-tune` have the full tables, in which **both readings are among those offered** uses the joint list of whole readings in every column. Every other set has one compact table, whose **both offered** row takes keys and chords from the lists offered by layer, and full and full eq from the joint list; its **per frame** row gives the mean number offered in those same lists.
";

pub fn render_agreement(sets: &[SetRecord]) -> String {
    let leading = named(sets, &LEADING_SETS, |s| &s.name).into_iter().filter_map(render_set);
    let rest = sets.iter().filter(|s| !LEADING_SETS.contains(&s.name.as_str()));
    let compact: Vec<String> = rest.filter_map(render_compact).collect();
    let mut sections: Vec<String> = std::iter::once(INTRODUCTION.to_string()).chain(leading).collect();
    sections.push(subsection("Other sets with two analyses", &compact.join("\n")));
    sections.join("\n")
}

/// Names a set, with its corpus in brackets when the tables elsewhere name it so.
pub(super) fn set_title(set: &str) -> String {
    let name = row_name(set);
    if name == set { format!("`{name}`") } else { format!("`{set}` ({name})") }
}

fn render_set(set: &SetRecord) -> Option<String> {
    let summary = set.agreement.as_ref()?;
    Some(format!(
        "### {}\n\n{}\nThe engine offers {:.2} readings per frame on average here, on the joint list.\n{}",
        set_title(&set.name),
        agreement_table(summary),
        summary.mean_offered,
        layer_table(summary).map_or(String::new(), |t| format!("\nOffered by layer:\n\n{t}"))
    ))
}

fn layer_table(summary: &AgreementSummary) -> Option<String> {
    let now = summary.layers.as_ref()?;
    let header = ["layer", "both offered", "per frame"];
    let count = |v: f64| format!("{v:.2}");
    let rows: Vec<Vec<String>> = LAYERS
        .iter()
        .enumerate()
        .map(|(layer, name)| {
            vec![
                if *name == "full" { "full".to_string() } else { name.to_string() },
                percent(now.coverage[layer]),
                count(now.mean_offered[layer]),
            ]
        })
        .collect();
    Some(table(&header, &rows))
}

fn agreement_table(summary: &AgreementSummary) -> String {
    let now = summary.now_consensus_rate.as_deref().unwrap_or_default();
    let rows: [(&str, &[f64]); 6] = [
        ("The two analysts give the same label", &summary.analyst_agreement),
        ("Where they agree, the engine's top reading matches them", &summary.consensus_rate),
        ("Where they agree, the reading held at the moment matches them", now),
        ("Target: how often a third expert would be expected to match them", &summary.target_consensus_rate),
        (
            "Where they disagree, the top reading matches one of them",
            &summary.disagreement_top_matches_either,
        ),
        ("Where they disagree, both readings are among those offered", &summary.disagreement_coverage),
    ];
    let row = |(name, values): &(&str, &[f64])| {
        std::iter::once(name.to_string()).chain(values.iter().map(|v| percent(*v))).collect()
    };
    let capitalized = |h: &'static str| match h {
        "full" => "full",
        "full eq" => "full eq",
        _ => h,
    };
    let header: Vec<&str> =
        std::iter::once("").chain(agreement_features().into_iter().map(capitalized)).collect();
    table(&header, &rows.iter().map(row).collect::<Vec<_>>())
}
