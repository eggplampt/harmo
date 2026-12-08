//! Renders the expert-agreement section: the full tables of `agreement`, then those of `agreement-tune`
//! and a compact table for every other set with pieces that have two analyses, each collapsed.

use super::markdown_agreement_compact::render_compact;
use super::markdown_blocks::{details, named, subsection};
use super::markdown_peer::render_peer;
use super::markdown_table::{percent, table};
use super::set_names::row_name;
use crate::bench::layer_coverage::LAYERS;
use crate::bench::metrics::AgreementSummary;
use crate::bench::report::{SetRecord, agreement_features};

/// The set whose tables lead the section, and the set whose tables follow it collapsed.
const LEADING_SET: &str = "agreement";
const COLLAPSED_SET: &str = "agreement-tune";

const INTRODUCTION: &str = "## Agreement with two experts

Experts do not always agree, so a single expert's analysis is not the only right answer. Some pieces have been analysed by two experts, and on those the engine is scored in two ways:
- **Where the experts agree,** by how often its top reading gives their common reading. The target is how often another expert would be expected to give it. If each expert gave the reading that most experts give at a rate *p*, independently of the others, two experts would agree at about *p*², so the target is the square root of the experts' rate of agreement. It is an expert's rate and not a ceiling: the engine can exceed it, and if some music is harder than the rest, an expert would give the common reading a little more often than the target says. Beside it is the **gap**: the experts' agreement with each other less the engine's mean agreement with one of them, over every frame both label. It makes no assumption about a reading that most experts give, and at zero the engine would differ from an expert no more often than another expert does.
- **Where the experts disagree,** by how often both of their readings are among those the engine offers, since either may be right. Higher is better, though offering more readings makes it easier, so the number offered is given beside it.

[Expert agreement](docs/measures.md#expert-agreement) in docs/measures.md defines these measures.
";

const LEADING_INTRODUCTION: &str = "`agreement` holds the 150 When in Rome pieces with two or more analyses: 100 Bach chorales and the Mozart piano sonatas. Each figure is a percentage of frames. The engine's figures where the experts agree are best read against the target row below them.
- **The reading held at the moment** is compared with the same experts. The target is meant for the top reading, which has heard the whole piece.
- **Full eq** counts two labels that differ only in how they are written as the same, for the experts as for the engine. Its column therefore covers different frames from the full column: experts whose labels are equivalent count as agreeing.
- **Both readings are among those offered** uses the list of up to four whole readings that the engine offers, in every column.
";

const LAYERS_INTRODUCTION: &str = "Offering whole readings has a drawback: two readings that differ only in key can take two of the four offered places, leaving no room for a reading with a different chord. So the engine also offers keys and chords on their own, up to four of each, which is called offering **by layer**; the list of whole readings is then called the **joint list**. Two quarter notes after a moment, a key or chord is offered when its **shortfall**, how far the best hypothesis holding it scores below the best hypothesis of all, is within a margin. Full numerals are offered by pairing each offered key with each offered chord. [Coverage by layer](docs/measures.md#coverage-by-layer) gives the details.

This table gives, for each layer, the percentage of the frames where the two experts differ in that layer on which both of their readings are offered (higher is better), and the mean number offered per frame.
";

const COLLAPSED_INTRODUCTION: &str = "`agreement-tune` is `agreement` without the pieces in the test split. It is the set by which a change to the engine is judged.
";

const COMPACT_INTRODUCTION: &str = "Other sets include some pieces with two analyses, and these tables cover only those pieces. TAVERN's pieces each have two analyses, and count under `tune-tavern` and `anet-test-tavern` but not under `agreement`. The target is in brackets after the engine's figure. In the **both offered** row, keys and chords are offered by layer, and full and full eq on the joint list; the **per frame** row gives the mean number offered in those same lists.
";

pub fn render_agreement(sets: &[SetRecord]) -> String {
    let find = |name: &str| named(sets, &[name], |s| &s.name).into_iter().next();
    let mut sections = vec![INTRODUCTION.to_string()];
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
    Some(subsection("`agreement`, every piece with two analyses", &body))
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
        ("The two analysts give the same label", &summary.analyst_agreement),
        ("Where they agree, the engine's top reading matches them", &summary.consensus_rate),
        ("Where they agree, the reading held at the moment matches them", now),
        ("Target: how often another expert would give their common reading", &summary.target_consensus_rate),
        ("Gap: the experts' agreement with each other less the engine's with one of them", &gap),
        (
            "Where they disagree, the top reading matches one of them",
            &summary.disagreement_top_matches_either,
        ),
        ("Where they disagree, both readings are among those offered", &summary.disagreement_coverage),
    ];
    let row = |(name, values): &(&str, &[f64])| {
        std::iter::once(name.to_string()).chain(values.iter().map(|v| percent(*v))).collect()
    };
    let header: Vec<&str> = std::iter::once("").chain(agreement_features()).collect();
    table(&header, &rows.iter().map(row).collect::<Vec<_>>())
}
