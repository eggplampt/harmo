//! Renders how often the key at the time is open between rival keys,
//! how often it is right when open and when settled, and where the open frames fall against two analysts.

use super::markdown_blocks::{details, subsection};
use super::markdown_table::{share, table};
use super::set_names::row_name;
use crate::bench::key_status_analysts::AnalystKeyStatus;
use crate::bench::key_status_counts::{FrameTally, KEY_STATUS_MARGINS, KeyStatusCounts};
use crate::bench::report::SetRecord;

const SUMMARY: &str = "At some moments the engine is nearly as sure of a rival key as of its key at the time, and the key is then called **open**; otherwise it is **settled**. This table gives the share of frames whose key is open at several margins, which set how close the rival key must score, and how often the key at the time is the main expert's when it is open and when it is settled. The key should be right more often when settled than when open.
";

const DEFINITIONS: &str = "The beam two quarter notes after a moment usually contains hypotheses in more than one key. The key at the time is the key in which its best hypothesis reads the moment, and the **rival key** is the key of the best hypothesis that reads it in another key. The key is **open** at a moment when the rival key's hypothesis scores within the interpretive margin of the best, the same margin at which `analyze` marks a span with `?` (given under **About this run**), and **settled** otherwise, including when no hypothesis in the beam reads the moment in another key. This follows Temperley's measure of tonal clarity, the ratio between the probabilities of the two most probable keys: a passage is clear in key when its most probable key is much more probable than the next (Temperley 2007, pp. 116–118). The search's scores are log scores, so the ratio becomes the gap between the two scores. Only frames that the main expert labels and that have a key at the time count.
- **Open at margin 0.5, 1 and 2** is the share of those frames whose key is open when the margin takes each of these values, to show how the share grows with the margin.
- **Right when open** and **right when settled** are the shares of the open frames and of the settled frames, at the interpretive margin, whose key at the time is the main expert's key.
";

const ANALYSTS_SUMMARY: &str = "On the pieces with two analyses, this table gives the share of frames whose key is open, by how the two experts' keys relate. The key should be open more often where the experts' keys differ than where they agree.
";

const ANALYSTS_DEFINITIONS: &str = "On the pieces with two analyses, the frames that both analysts label are sorted by how their labels relate, and each **open** column gives the share of them whose key is open at the interpretive margin. Each pair of analysts of a piece counts once. **Keys differ** takes every frame where the analysts' keys differ, and the next two columns take two of its classes of disagreement (see **Where the experts of `agreement-tune` disagree, by class**): **tonicization vs modulation**, where one analyst reads an applied chord and the other a change into the key it tonicizes, and **different key, same chord**, where both name the same chord in different keys. **Keys agree** takes the frames where the analysts' keys are the same.
";

/// Renders the subsection for `sets`, with the analysts' table for those that have two analyses.
pub fn render_key_status(sets: &[&SetRecord]) -> String {
    let analysed: Vec<&&SetRecord> =
        sets.iter().filter(|s| s.key_status.is_some_and(|k| k.analysts.is_some())).collect();
    let body = format!(
        "{SUMMARY}\n{}\n{}\n{ANALYSTS_SUMMARY}\n{}\n{}",
        details("How open and settled are defined", DEFINITIONS),
        status_table(sets),
        details("How the frames are sorted", ANALYSTS_DEFINITIONS),
        analysts_table(&analysed)
    );
    subsection("How often the key at the time is open to a rival key", &body)
}

fn status_table(sets: &[&SetRecord]) -> String {
    let mut header = vec!["set".to_string(), "frames".to_string()];
    header.extend(KEY_STATUS_MARGINS.iter().map(|m| format!("open at margin {m}")));
    header.extend(["right when open".to_string(), "right when settled".to_string()]);
    let row = |set: &&SetRecord| {
        let cells = set.key_status.as_ref().map_or(vec![], status_cells);
        std::iter::once(row_name(&set.name)).chain(cells).collect()
    };
    let rows: Vec<Vec<String>> = sets.iter().map(row).collect();
    table(&header.iter().map(String::as_str).collect::<Vec<_>>(), &rows)
}

fn status_cells(counts: &KeyStatusCounts) -> Vec<String> {
    let open = counts.open_by_margin.iter().map(|&open| share(open, counts.frames));
    let right = [counts.open_right, counts.settled_right].map(tally_share);
    std::iter::once(counts.frames.to_string()).chain(open).chain(right).collect()
}

fn analysts_table(sets: &[&&SetRecord]) -> String {
    let header = [
        "set",
        "keys differ: frames",
        "keys differ: open",
        "tonicization vs modulation: frames",
        "tonicization vs modulation: open",
        "different key, same chord: frames",
        "different key, same chord: open",
        "keys agree: frames",
        "keys agree: open",
    ];
    let row = |set: &&&SetRecord| {
        let cells = set.key_status.and_then(|k| k.analysts).map_or(vec![], |a| analyst_cells(&a));
        std::iter::once(row_name(&set.name)).chain(cells).collect()
    };
    table(&header, &sets.iter().map(row).collect::<Vec<_>>())
}

fn analyst_cells(counts: &AnalystKeyStatus) -> Vec<String> {
    let tallies = [counts.keys_differ, counts.tonicization, counts.same_chord, counts.keys_agree];
    tallies.iter().flat_map(|t| [t.frames.to_string(), tally_share(*t)]).collect()
}

fn tally_share(tally: FrameTally) -> String {
    share(tally.with, tally.frames)
}
