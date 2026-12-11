//! The `analyze` and `rules` commands.

use crate::bench::runner::EvalConfig;
use crate::cli_analyze_cadences::cadence_lines;
use crate::cli_analyze_key_changes::key_change_lines;
use crate::cli_analyze_key_status::key_status_line;
use crate::cli_analyze_phrases::phrase_lines;
use crate::cli_args::Args;
use crate::cli_config::eval_config;
use crate::cli_overrides::load_overrides;
use crate::engine::ruleset::RuleSet;
use crate::engine::search::{Analysis, Config, analyze};
use crate::output::analysis::{AnalysisOutput, SegmentOutput, Status, build_output};
use crate::output::offers::{JointOfferOutput, OffersOutput};
use crate::rules::default_rules;
use crate::rules::sources::SOURCES;
use crate::score::model::Score;
use crate::score::musicxml::read_score;
use crate::score::slicing::{Slice, slice_score};
use std::path::Path;

pub fn run(args: &Args) -> Result<(), String> {
    let path = args.positional(0).ok_or("analyze needs a score path")?;
    let output = analyze_score(args, &read_score(Path::new(path))?)?;
    if args.has("json") {
        println!("{}", serde_json::to_string_pretty(&output).map_err(|e| e.to_string())?);
        return Ok(());
    }
    for segment in &output.segments {
        println!("{}", segment_line(segment));
        if let Some(line) =
            segment.key_status.as_ref().and_then(|status| key_status_line(status, &segment.reading.key))
        {
            println!("            {line}");
        }
    }
    println!();
    for line in cadence_lines(&output.cadences) {
        println!("{line}");
    }
    println!();
    for line in phrase_lines(&output.phrases) {
        println!("{line}");
    }
    println!();
    for line in key_change_lines(&output.key_changes) {
        println!("{line}");
    }
    Ok(())
}

/// Analyzes a score with the offer settings given on the command line and returns the analysis document.
pub fn analyze_score(args: &Args, score: &Score) -> Result<AnalysisOutput, String> {
    Ok(search_score(args, score)?.output(score))
}

/// The search of a score, with the rules and settings it ran under.
pub struct ScoreSearch {
    pub slices: Vec<Slice>,
    pub analysis: Analysis,
    pub rules: RuleSet,
    pub config: EvalConfig,
}

impl ScoreSearch {
    /// Returns the analysis document of the searched score.
    pub fn output(&self, score: &Score) -> AnalysisOutput {
        build_output(score, &self.slices, &self.analysis, &self.rules, &self.config)
    }
}

/// Searches a score with the offer settings given on the command line.
pub fn search_score(args: &Args, score: &Score) -> Result<ScoreSearch, String> {
    search_score_with(args, score, |_| {})
}

/// Searches a score as `search_score` does, with the settings changed by `adjust`.
pub fn search_score_with(
    args: &Args,
    score: &Score,
    adjust: impl FnOnce(&mut EvalConfig),
) -> Result<ScoreSearch, String> {
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let slices = slice_score(score);
    let mut config = offer_config(args)?;
    adjust(&mut config);
    let analysis = analyze(&slices, &rules, &config.engine);
    Ok(ScoreSearch { slices, analysis, rules, config })
}

/// Returns the settings given on the command line, as `bench` reads them, recording pruning for the rank
/// histories.
fn offer_config(args: &Args) -> Result<EvalConfig, String> {
    let config = eval_config(args)?;
    Ok(EvalConfig { engine: Config { record_pruning: true, ..config.engine }, ..config })
}

/// Formats a span with a `?` when it is interpretive, then up to three other readings offered for it at the
/// time and, where they differ, those offered once settled.
fn segment_line(segment: &SegmentOutput) -> String {
    let marker = if segment.status == Status::Interpretive { "?" } else { " " };
    let (now, settled) = (others(segment, &segment.offered), others(segment, &segment.settled));
    let settled = if same_readings(&segment.settled, &segment.offered) {
        String::new()
    } else {
        let listed = if settled.is_empty() { "none".to_string() } else { settled.join(", ") };
        format!("{}two bars on: {listed}", if now.is_empty() { "" } else { "; " })
    };
    format!(
        "m{:<5} {:>7.2}  {:<4} {:<10}{marker} {}{settled}",
        segment.measure,
        segment.start,
        segment.reading.key,
        segment.reading.figure,
        now.join(", ")
    )
}

/// Reports whether two lists offer the same readings in the same order.
fn same_readings(a: &OffersOutput, b: &OffersOutput) -> bool {
    a.joint.len() == b.joint.len() && a.joint.iter().zip(&b.joint).all(|(x, y)| x.reading == y.reading)
}

/// Describes up to three readings offered for a span other than its own reading, each with its score gap.
fn others(segment: &SegmentOutput, offered: &OffersOutput) -> Vec<String> {
    let others = offered.joint.iter().filter(|offer| offer.reading != segment.reading);
    let describe = |o: &JointOfferOutput| {
        let level = o.detail.as_ref().map_or(String::new(), |d| format!(", {}", d.segmentation));
        let added = match (o.heard_at_beat, o.recalled, o.merged, o.named_by_evidence) {
            (true, _, _, _) => ", at the beat",
            (_, true, _, _) => ", recalled",
            (_, _, true, _) => ", merged at a new chord",
            (_, _, _, true) => ", named by the notes",
            _ => "",
        };
        format!("{}: {} (-{:.1}{level}{added})", o.reading.key, o.reading.figure, o.score_gap)
    };
    others.take(3).map(describe).collect()
}

pub fn print_rules() {
    for rule in default_rules() {
        let hooks = rule.hook_kinds().join(", ");
        println!("{} [{:?}, {hooks}] weight {}", rule.id, rule.topic, rule.default_weight);
        println!("    {}", rule.summary);
        for citation in rule.citations {
            println!("    - {} {}", citation.source, citation.locator);
        }
        for param in rule.params {
            println!("    param {}.{} = {} {}", rule.id, param.name, param.default, param.unit);
            println!("        {}", param.provenance);
        }
    }
    println!("\nmemory (what the rules read of the music heard so far; these score nothing):");
    for kind in crate::memory::KINDS {
        println!("{}", kind.id);
        println!("    {}", kind.summary);
        for citation in kind.citations {
            println!("    - {} {}", citation.source, citation.locator);
        }
        for param in kind.params {
            println!("    param {}.{} = {} {}", kind.id, param.name, param.default, param.unit);
            println!("        {}", param.provenance);
        }
    }
    println!("\ncadence detector (reads the key layer's readings after the search and scores nothing):");
    for rule in crate::cadence::rules::CADENCE_RULES {
        println!("{}", rule.id);
        println!("    {}", rule.summary);
        for citation in rule.citations {
            println!("    - {} {}", citation.source, citation.locator);
        }
    }
    println!("\nphrase reader (reads the score and the cadences after the search and scores nothing):");
    for rule in crate::phrase::rules::PHRASE_RULES {
        println!("{}", rule.id);
        println!("    {}", rule.summary);
        for citation in rule.citations {
            println!("    - {} {}", citation.source, citation.locator);
        }
    }
    println!("\nkey changes (read from the readings after the search; these score nothing):");
    for rule in crate::modulation::rules::MODULATION_RULES {
        println!("{}", rule.id);
        println!("    {}", rule.summary);
        for citation in rule.citations {
            println!("    - {} {}", citation.source, citation.locator);
        }
    }
    println!("\ntonicizations (read from the readings after the search; these score nothing):");
    for rule in crate::tonicization::rules::TONICIZATION_RULES {
        println!("{}", rule.id);
        println!("    {}", rule.summary);
        for citation in rule.citations {
            println!("    - {} {}", citation.source, citation.locator);
        }
    }
    println!("\nsources:");
    for source in SOURCES {
        println!("  {}: {}", source.id, source.reference);
    }
}
