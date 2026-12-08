//! Renders the expert-agreement section: the second expert judged by the practical rules, the tables of
//! `agreement`, then those of `agreement-tune` and of every other set with pieces that have two analyses,
//! each collapsed, and the engine as a third expert.

use super::markdown_agreement_compact::{COLUMNS, HEADER, render_compact};
use super::markdown_blocks::{details, named, subsection};
use super::markdown_peer::render_peer;
use super::markdown_practical::peer_table;
use super::markdown_table::{percent, table};
use super::set_names::row_name;
use crate::bench::layer_coverage::LAYERS;
use crate::bench::metrics::AgreementSummary;
use crate::bench::report::SetRecord;

/// The set whose tables lead the section, and the set whose tables follow it collapsed.
const LEADING_SET: &str = "agreement";
const COLLAPSED_SET: &str = "agreement-tune";

const INTRODUCTION: &str = "## Agreement with two experts

Experts do not always agree, so a single expert's analysis is not the only right answer. `agreement` holds the 150 When in Rome pieces with two or more analyses: 100 Bach chorales and the Mozart piano sonatas. TAVERN's pieces each have two analyses as well, and count under `tune` and the test pieces but not under `agreement`. These pieces show how far experts differ from each other, and so how far the engine's differences from one expert are of the same kind. [Expert agreement](docs/measures.md#expert-agreement) in docs/measures.md defines the measures.
";

const PEER_INTRODUCTION: &str = "The second expert's labels are put through the same rules as a reading, against the main expert's. The rows beside them judge the final reading against the main expert alone, so that the two are measured alike; the categories elsewhere, which count matching either expert as right, are higher. The second expert's **unexplained** share is music where two experts differ in a way the rules do not account for, which shows how far that category overstates what is wrong.
";

const LEADING_INTRODUCTION: &str = "Where the experts agree, the engine is scored by how often its final reading gives the label they agree on. The **target** is how often a third expert would be expected to give it: if each expert independently gave the reading that most experts would give at some rate *p*, two experts would agree at about *p*², so the target is the square root of the experts' rate of agreement. It is the rate expected of another expert, not a ceiling. Beside it is the **gap**: how many points less often the engine agrees with one of the experts (on average over the two) than the two experts agree with each other, over every frame both label; at zero, the engine would differ from an expert no more often than another expert does. Where the experts disagree, either may be right, so the engine is scored by how often both of their readings are among those it offers, on the list of up to four whole readings.

The columns compare the key, the chord and the full label exactly, and the last column counts labels written differently as the same, for the experts as for the engine; it therefore covers different frames from the full column. Each figure is a percentage of frames.
";

const LAYERS_INTRODUCTION: &str = "Offering whole readings has a drawback: two readings that differ only in key can take two of the four offered places, leaving no room for a reading with a different chord. So the engine also offers keys and chords on their own, up to four of each, which is called offering **by layer**; the list of whole readings is then called the **joint list**. Two quarter notes after a moment, a key or chord is offered when its **shortfall**, how far the best hypothesis containing it scores below the best hypothesis of all, is within a margin. [Coverage by layer](docs/measures.md#coverage-by-layer) gives the details.

This table gives the percentage of the frames where the two experts give different keys (or chords, or full labels) on which both of their readings are offered (higher is better), and the mean number offered per frame.
";

const COLLAPSED_INTRODUCTION: &str = "`agreement-tune` is `agreement` without the pieces in the test split. It is the set by which a change to the engine is judged.
";

const COMPACT_INTRODUCTION: &str = "Other sets include some pieces with two analyses, and these tables cover only those pieces. The target is in brackets after the engine's figure. In the row of readings offered where the experts disagree, keys and chords are offered by layer, and full labels on the joint list; the last row gives the mean number offered in those same lists.
";

pub fn render_agreement(sets: &[SetRecord]) -> String {
    let find = |name: &str| named(sets, &[name], |s| &s.name).into_iter().next();
    let mut sections = vec![INTRODUCTION.to_string()];
    let peers = named(sets, &["agreement", "agreement-tune", "tune-tavern"], |s| &s.name);
    if peers.iter().any(|s| s.practical.as_ref().is_some_and(|p| p.peer_frames > 0)) {
        let body = format!("{PEER_INTRODUCTION}\n{}", peer_table(&peers));
        sections.push(subsection("The second expert under the same rules", &body));
    }
    sections.extend(find(LEADING_SET).and_then(render_leading));
    sections.extend(find(COLLAPSED_SET).and_then(render_collapsed));
    let rest = sets.iter().filter(|s| s.name != LEADING_SET && s.name != COLLAPSED_SET);
    let compact: Vec<String> = rest.filter_map(render_compact).collect();
    let compact_body = format!("{COMPACT_INTRODUCTION}\n{}", compact.join("\n"));
    sections.push(details("The same figures for the other sets with two analyses", &compact_body));
    sections.push(render_peer(sets));
    sections.join("\n")
}

/// Names a set, with its corpus in brackets when the tables elsewhere name it so.
pub(super) fn set_title(set: &str) -> String {
    let name = row_name(set);
    if name == set { format!("`{name}`") } else { format!("`{set}` ({name})") }
}

fn render_leading(set: &SetRecord) -> Option<String> {
    let summary = set.agreement.as_ref()?;
    let body = format!("{LEADING_INTRODUCTION}\n{}", tables(summary, ""));
    Some(subsection("Where the experts agree and where they disagree", &body))
}

fn render_collapsed(set: &SetRecord) -> Option<String> {
    let summary = set.agreement.as_ref()?;
    let body = format!("{COLLAPSED_INTRODUCTION}\n{}", tables(summary, "\n"));
    Some(details("The same figures for <code>agreement-tune</code>", &body))
}

/// Renders the agreement table, the mean number offered on the joint list, and the table by layer,
/// which follows a subsection header when `layers_header` is empty.
fn tables(summary: &AgreementSummary, layers_header: &str) -> String {
    let layers = layer_table(summary).map_or(String::new(), |t| {
        if layers_header.is_empty() {
            format!(
                "\n{}",
                subsection("Keys and chords offered on their own", &format!("{LAYERS_INTRODUCTION}\n{t}"))
            )
        } else {
            format!("\nOffered by layer:\n\n{t}")
        }
    });
    format!(
        "{}\nThe engine offers {:.2} whole readings per frame on average here.\n{layers}",
        agreement_table(summary),
        summary.mean_offered,
    )
}

fn layer_table(summary: &AgreementSummary) -> Option<String> {
    let now = summary.layers.as_ref()?;
    let header = ["layer", "both offered", "per frame"];
    let count = |v: f64| format!("{v:.2}");
    let rows: Vec<Vec<String>> = LAYERS
        .iter()
        .enumerate()
        .map(|(layer, name)| {
            vec![name.to_string(), percent(now.coverage[layer]), count(now.mean_offered[layer])]
        })
        .collect();
    Some(table(&header, &rows))
}

fn agreement_table(summary: &AgreementSummary) -> String {
    let now = summary.now_consensus_rate.as_deref().unwrap_or_default();
    let gap = summary.gap_to_analysts().unwrap_or_default();
    let rows: [(&str, &[f64]); 7] = [
        ("The two experts give the same label", &summary.analyst_agreement),
        ("Where they agree, the engine's final reading gives the same label", &summary.consensus_rate),
        ("Where they agree, the engine's reading at the time gives the same label", now),
        (
            "Target: how often a third expert would be expected to give the label they agree on",
            &summary.target_consensus_rate,
        ),
        (
            "Gap: how many points less often the engine agrees with one expert than the experts agree with each other",
            &gap,
        ),
        (
            "Where they disagree, the final reading gives one of their labels",
            &summary.disagreement_top_matches_either,
        ),
        ("Where they disagree, the engine offers both of their readings", &summary.disagreement_coverage),
    ];
    let row = |(name, values): &(&str, &[f64])| {
        let cells = COLUMNS.map(|i| values.get(i).map_or(String::new(), |v| percent(*v)));
        std::iter::once(name.to_string()).chain(cells).collect()
    };
    table(&HEADER, &rows.iter().map(row).collect::<Vec<_>>())
}
