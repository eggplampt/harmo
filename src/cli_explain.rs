//! The `explain` command: the teacher's explanation of the reading of one place in a score, written by the
//! viewer's own wording code, with the rules, their sources and the places in the code behind it on request.

use crate::bench::offer_filter::FILTER_CODE;
use crate::bench::runner::{EvalConfig, OFFER_CODE};
use crate::cli_analyze::search_score;
use crate::cli_args::Args;
use crate::cli_explain_moment::{Moment, MomentOutput, UnofferedOutput};
use crate::engine::near_copies::NEAR_COPIES_CODE;
use crate::engine::parents::PARENTS_CODE;
use crate::engine::path::settled_segments;
use crate::engine::pruning::PRUNING_CODE;
use crate::output::analysis::{AnalysisOutput, SegmentOutput};
use crate::output::analysis::{ReadingOutput, reading_output};
use crate::score::musicxml::read_score;
use crate::theory::label::Label;
use serde::Serialize;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// The viewer's explanation, bundled for Node by `viewer/build.mjs`.
const EXPLAIN_SCRIPT: &str = include_str!("../viewer/dist/harmo-explain.cjs");

/// What the script receives: the analysis document, the span that holds the moment, the readings offered at
/// the moment, the reading to explain and, when it is not offered there, why not, and what to print.
#[derive(Serialize)]
struct Request<'a> {
    document: &'a AnalysisOutput,
    segment: usize,
    moment: MomentOutput,
    reading: Option<&'a str>,
    unoffered: Option<UnofferedOutput>,
    sources: bool,
    code: bool,
    decisions: Vec<Decision>,
}

/// A decision of the search, outside the rules, that shaped what is offered at the span, with where it is made.
#[derive(Serialize)]
struct Decision {
    name: &'static str,
    detail: String,
    code: &'static str,
}

pub fn run(args: &Args) -> Result<(), String> {
    let usage = "explain needs a score path and a place, as MEASURE.BEAT (such as 15.2)";
    let path = args.positional(0).ok_or(usage)?;
    let place = args.positional(1).ok_or(usage)?;
    let score = read_score(Path::new(path))?;
    let time = time_of(&score, place)?;
    let search = search_score(args, &score)?;
    let document = search.output(&score);
    let at = search
        .slices
        .iter()
        .rposition(|s| s.start <= time + 1e-6)
        .ok_or_else(|| format!("no music begins by {place}"))?;
    let settled = settled_segments(&search.analysis, &search.slices);
    let segment =
        settled.iter().position(|s| s.slices.0 <= at && at < s.slices.1).expect("a span holds every slice");
    let reading = args.value("reading");
    let wanted = |label: &Label| match reading {
        Some(name) => is_named(&reading_output(label, crate::engine::model::Category::Diatonic), name),
        None => *label == settled[segment].label,
    };
    let moment = Moment { search: &search, score: &score, at };
    let moment_output = moment.output(&settled[segment]);
    let heard_first = &document.segments[segment].reading;
    let is_offered = moment_output.offered.joint.iter().any(|offer| match reading {
        Some(name) => is_named(&offer.reading, name),
        None => offer.reading == *heard_first,
    });
    let request = Request {
        document: &document,
        segment,
        moment: moment_output,
        reading,
        unoffered: (!is_offered).then(|| moment.unoffered(&wanted)),
        sources: args.has("sources"),
        code: args.has("code"),
        decisions: decisions(&document.segments[segment], &search.config),
    };
    let json = serde_json::to_string(&request).map_err(|e| e.to_string())?;
    let script = std::env::temp_dir().join(format!("harmo-explain-{}.cjs", std::process::id()));
    std::fs::write(&script, EXPLAIN_SCRIPT).map_err(|e| e.to_string())?;
    let child = Command::new("node").arg(&script).stdin(Stdio::piped()).stdout(Stdio::inherit()).spawn();
    let mut child = child.map_err(|e| format!("explain needs Node.js on the path: {e}"))?;
    child.stdin.take().expect("stdin is piped").write_all(json.as_bytes()).map_err(|e| e.to_string())?;
    let status = child.wait().map_err(|e| e.to_string())?;
    let _ = std::fs::remove_file(&script);
    if status.success() { Ok(()) } else { Err("the explanation script failed".to_string()) }
}

/// Reports whether a reading is the one named by its figure, or as `FIGURE in KEY`.
fn is_named(reading: &ReadingOutput, name: &str) -> bool {
    reading.figure == name || format!("{} in {}", reading.figure, reading.key) == name
}

/// Reads a place written as MEASURE.BEAT, beats counted in quarter notes from 1, as the start time it names.
fn time_of(score: &crate::score::model::Score, place: &str) -> Result<f64, String> {
    let (measure, beat) = place.split_once('.').unwrap_or((place, "1"));
    let beat: f64 = beat.parse().map_err(|_| format!("cannot read the beat of {place}"))?;
    let bar = score.measures.iter().find(|m| m.number == measure).ok_or(format!("no measure {measure}"))?;
    Ok(bar.start + beat - 1.0)
}

/// The search's decisions outside the rules that bear on what the span offers.
fn decisions(segment: &SegmentOutput, config: &EvalConfig) -> Vec<Decision> {
    let offered = &segment.offered.joint;
    let engine = &config.engine;
    let mut list = vec![
        Decision {
            name: "offer margin",
            detail: format!(
                "readings within {} of the best are offered; here {}",
                config.offer_margin,
                offered
                    .iter()
                    .map(|o| format!("{} in {} {:.2}", o.reading.figure, o.reading.key, o.score_gap))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            code: OFFER_CODE,
        },
        Decision {
            name: "offer count",
            detail: format!(
                "at most {} readings are offered; here {}{}",
                config.offer_count,
                offered.len(),
                if offered.len() == config.offer_count { ", so the list is full" } else { "" }
            ),
            code: OFFER_CODE,
        },
        Decision { name: "offer filter", detail: format!("{:?}", config.offer_filter), code: FILTER_CODE },
        Decision {
            name: "parent choice",
            detail: format!(
                "each new reading opens after the best parent, the best parent in another key, \
                 and parents in up to {} chords and {} histories",
                engine.chord_parents, engine.history_parents
            ),
            code: PARENTS_CODE,
        },
        Decision {
            name: "near-copy collapsing",
            detail: if engine.near_copies { "on".to_string() } else { "off".to_string() },
            code: NEAR_COPIES_CODE,
        },
    ];
    for alternative in &segment.pruned_alternatives {
        let left = alternative.rank_history.iter().rev().find_map(|change| change.left_beam.as_ref());
        list.push(Decision {
            name: "pruning",
            detail: format!(
                "{} in {} left the beam{}",
                alternative.reading.figure,
                alternative.reading.key,
                left.map(|d| format!(": {}", serde_json::to_string(d).unwrap_or_default()))
                    .unwrap_or_default()
            ),
            code: PRUNING_CODE,
        });
    }
    list
}
