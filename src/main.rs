//! Command-line entry point: `harmo analyze | view | explain | bench | compare-runs | differences | results | sweep | inspect | labelfit | rules`
//! and the probes.

use harmo::bench::equivalence::{Credit, EQUIVALENCES, Equivalences};
use harmo::bench::manifest::Manifest;
use harmo::bench::report::{self, RunRecord};
use harmo::bench::report_headline::{DETAIL, Headline, print_headline, print_order_share};
use harmo::bench::runner::PieceResult;
use harmo::bench::runner::{BenchPiece, EvalConfig, evaluate, load_pieces};
use harmo::bench::sweep::{SweepSpec, run_sweep};
use harmo::bench::{
    bootstrap_coverage, bootstrap_delay, bootstrap_stability, cadence_summary, closure_intervals,
    closure_offered, phrase_summary,
};
use harmo::bench::{report_committed_key, report_key_status, report_offer_delay};
use harmo::cli_args::Args;
use harmo::cli_overrides::load_overrides;
use harmo::differences::alternatives_run;
use harmo::differences::offered_summary::OfferedSetDifferences;
use harmo::differences::report_text::print_report;
use harmo::differences::report_text_offered::print_offered_report;
use harmo::differences::summary as differences_summary;
use harmo::engine::chord_hooks::RivalKind;
use harmo::engine::ruleset::RuleSet;
use harmo::engine::search::Config;
use harmo::results::markdown::render;
use harmo::results::record::ResultsRecord;
use harmo::rules::default_rules;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

const USAGE: &str = "usage:
  harmo analyze <score.mxl|musicxml> [--json]
  harmo view <score.mxl|musicxml> --out PAGE.html [--verovio PATH|URL] [--title TEXT] [--expert] [--bars N]
  harmo explain <score.mxl|musicxml> MEASURE.BEAT [--reading TEXT] [--sources] [--code]
  harmo bench [--set NAME]... [--label TEXT] [--compare RUN.json] [--limit N] [--cadences] [--calibration] [--detail]
  harmo compare-runs BEFORE.json [AFTER.json] [--piece TEXT] [--limit N] [--json]
    (AFTER is runs/latest.json by default)
  harmo differences [--set NAME]... [--ranked-first] [--compare FILE] [--json] [--limit N]
  harmo results [--out FILE] [--limit N]
  harmo sweep <sweep.json> [--limit N]
  harmo inspect <piece-id> [--analyst NAME]
  harmo probe-fit [--set NAME]... [--oracle-weight X] [--cost X]
  harmo probe-cadences [--set NAME]... [--lone]
  harmo probe-lost [--set NAME]... [--facts]
  harmo probe-recovery [--set NAME]...
  harmo probe-ranked-low [--set NAME]... [--contrast [--form FILE]]
  harmo practical-sample [--set NAME]... [--count N] [--seed N] [--trials | --alternatives [--only RULE]] | --at PLACES.json
  harmo labelfit [--set NAME]... [--piece TEXT [--measures A-B]] [--min-gain FRAMES] [--top N] [--json]
  harmo rules
common options: --data DIR (default: data) --pieces FILE (only the pieces whose ids it lists, one to a line)
  --beam N --beam-margin X --each-key 0|1 --chord-hypotheses N --candidates N
  --offer-count N --offer-margin X --offer-lag QUARTERS
  --settled-lag QUARTERS (bench: how long after each moment the readings offered are judged for the
    figures that decide whether a change is kept, 8 by default)
  --key-offer-margin X --chord-offer-margin X --numeral-offer-margin X (the margins of readings
    offered one layer at a time) --interpretive-margin X (the margin within which another
    reading marks a span as open to interpretation)
  --offer-delays (bench: also measure how soon each expert reading is first offered, saved in the run)
  --calibration (bench: also measure how often a reading below the best is an expert's, by its score gap, saved in the run)
  --timing-tolerance QUARTERS (how far the timing equivalence looks for a shifted label)
  --detail-limit QUARTERS (the longest brief chord that the level-of-detail equivalence credits)
  --pivot-limit QUARTERS (the farthest apart two readings may write one change of key for the pivot equivalence)
  --without-equivalence NAME (repeatable: leave one of the equivalences out, such as bass)
  --defer-change QUARTERS [--defer-departures] (round 12 probe: pruning leaves out the charges
    for a change of key until it has lasted that long)
  --weights FILE, --params FILE: JSON objects of rule weights by rule id and of rule
    parameters by <rule id>.<parameter name> (listed by harmo rules)
set aliases: test (AugmentedNet test split), dev (AugmentedNet validation split),
  tune (every piece outside the test split), each with its per-corpus subsets";

/// A piece that could not be loaded: its id and the reason.
type LoadFailure = (String, String);

/// The AugmentedNet modules, which the test and dev aliases report one by one.
const ANET_MODULES: &[&str] = &["wir", "abc_dcml", "mps", "wirwtc", "haydnsun", "tavern", "bps"];
/// The When in Rome categories whose pieces belong to no AugmentedNet module.
const OTHER_CATEGORIES: &[&str] =
    &["early_choral", "keyboard_other", "openscore-liedercorpus", "textbooks", "variations_and_grounds"];

fn main() {
    let args = Args::parse(std::env::args().skip(1));
    if args.wants_help() {
        println!("{USAGE}");
        return;
    }
    let result = match args.command() {
        Some("analyze") => harmo::cli_analyze::run(&args),
        Some("view") => harmo::cli_view::run(&args),
        Some("explain") => harmo::cli_explain::run(&args),
        Some("bench") => bench(&args),
        Some("compare-runs") => harmo::cli_compare_runs::run(&args),
        Some("differences") => differences(&args),
        Some("practical-sample") => practical_sample(&args),
        Some("probe-fit") => probe_fit(&args),
        Some("probe-cadences") => probe_cadences(&args),
        Some("probe-lost") => probe_lost(&args),
        Some("probe-recovery") => probe_recovery(&args),
        Some("probe-ranked-low") => probe_ranked_low(&args),
        Some("results") => results(&args),
        Some("sweep") => sweep(&args),
        Some("inspect") => {
            load_overrides(&args).and_then(|w| harmo::cli_inspect::run(&args, &w, &eval_config(&args)?))
        }
        Some("labelfit") => harmo::cli_labelfit::run(&args, &expand_sets(&args.values("set"), &[])),
        Some("rules") => {
            harmo::cli_analyze::print_rules();
            Ok(())
        }
        _ => Err(USAGE.to_string()),
    };
    if let Err(message) = result {
        eprintln!("{message}");
        std::process::exit(1);
    }
}

fn bench(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["test"]);
    let rules = RuleSet::new(catalog_with_oracle(args), &load_overrides(args)?)?;
    let config = EvalConfig { measure_offer_delays: true, ..eval_config(args)? };
    let pieces = load(args, &sets)?;
    let started = Instant::now();
    let results = evaluate(&pieces, &rules, &config);
    let seconds = started.elapsed().as_secs_f64();
    let sets_summary = report::summarize(&results, &sets);
    let previous_path =
        args.value("compare").map(PathBuf::from).unwrap_or_else(|| PathBuf::from("runs/latest.json"));
    let previous = report::load(&previous_path).ok();
    let headline = Headline::new(&results, previous.as_ref(), headline_sets(&args.values("set"), &sets));
    print_headline(&headline);
    harmo::bench::expert_context::print_tallies();
    if config.measure_cadences {
        print_cadences(&results, previous.as_ref());
    }
    if args.has("detail") {
        print_order_share(&headline);
        print_detail(&sets_summary, &results, previous.as_ref());
        let slices: usize = results.iter().map(|r| r.slices).sum();
        println!("\nanalyzed {} pieces ({slices} slices) in {seconds:.2}s", results.len());
        report::print_timing(&results);
    } else {
        println!("\n{DETAIL}");
    }
    let record = RunRecord {
        label: args.value("label").unwrap_or("run").to_string(),
        timestamp: now(),
        seconds,
        settings: settings_of(&config),
        weights: rules.rules.iter().zip(&rules.weights).map(|(r, w)| (r.id.to_string(), *w)).collect(),
        params: rules.overridden_params().into_iter().collect(),
        sets: sets_summary,
        pieces: report::piece_records(&results),
    };
    let path = PathBuf::from(format!("runs/{}-{}.json", record.timestamp, record.label));
    report::save(&record, &path)?;
    report::save(&record, Path::new("runs/latest.json"))?;
    println!("saved {}", path.display());
    Ok(())
}

/// Prints the cadence and phrase figures: those of the readings offered, which decide, then those of the readings
/// ranked first, for information, each with its changes from the previous run.
fn print_cadences(results: &[PieceResult], previous: Option<&RunRecord>) {
    closure_offered::print_offered(&closure_offered::offered_tables(results));
    if let Some(previous) = previous {
        closure_offered::print_offered_changes(results, previous);
    }
    println!(
        "
the readings ranked first, for information:"
    );
    cadence_summary::print_cadences(&cadence_summary::summarize_cadences(results));
    phrase_summary::print_phrases(&phrase_summary::summarize_phrases(results));
    closure_intervals::print_closure(&closure_intervals::closure_tables(results));
    if let Some(previous) = previous {
        closure_intervals::print_closure_changes(results, previous);
    }
}

/// Prints every figure of `bench` in full: the comparison with published systems, the equivalences behind the labels
/// written differently, where two experts differ, the listener's figures, and the practical verdicts, with their
/// changes from the previous run.
fn print_detail(sets_summary: &[report::SetRecord], results: &[PieceResult], previous: Option<&RunRecord>) {
    report::print_published(sets_summary);
    report::print_equivalence_credits(sets_summary);
    report::print_agreement(sets_summary);
    report::print_listener(sets_summary);
    report_offer_delay::print_offer_delays(sets_summary);
    report_key_status::print_key_status(sets_summary);
    report_committed_key::print_committed_keys(sets_summary, results);
    harmo::bench::report_practical::print_practical(sets_summary);
    if let Some(previous) = previous {
        println!();
        bootstrap_coverage::print_layer_coverage_intervals(sets_summary, results, previous);
        harmo::bench::bootstrap_practical::print_practical_intervals(sets_summary, results, previous);
        harmo::bench::bootstrap_offered::print_offered_intervals(sets_summary, results, previous);
        bootstrap_stability::print_stability_intervals(sets_summary, results, previous);
        bootstrap_delay::print_delay_intervals(sets_summary, results, previous);
    }
}

/// Returns the sets that `bench` reports on, as named on the command line with `tune` first,
/// each with its collections among the sets evaluated.
fn headline_sets(named: &[String], evaluated: &[String]) -> Vec<(String, Vec<String>)> {
    let parent = |name: &str| match name {
        "test" => "anet-test".to_string(),
        "dev" => "anet-validation".to_string(),
        other => other.to_string(),
    };
    let mut sets: Vec<String> = if named.is_empty() {
        vec!["anet-test".to_string()]
    } else {
        named.iter().map(|n| parent(n)).collect()
    };
    sets.sort_by_key(|set| set != "tune");
    let collections = |set: &String| {
        let prefix = format!("{set}-");
        evaluated.iter().filter(|name| name.starts_with(&prefix)).cloned().collect()
    };
    sets.iter().map(|set| (set.clone(), collections(set))).collect()
}

/// Returns the default rules, with the oracle probe added when `--oracle MODE` is given.
fn catalog_with_oracle(args: &Args) -> Vec<harmo::engine::rule::Rule> {
    let mut catalog = default_rules();
    if let Some(mode) = args.value("oracle") {
        catalog.extend_from_slice(harmo::bench::oracle::rules_for(mode));
    }
    if let Some(uses) = args.value("expert-context") {
        catalog.extend(harmo::bench::expert_context::rules_for(uses));
    }
    catalog
}

/// Draws moments for a judge from each group of practical verdicts and prints them as JSON,
/// or with `--at` prints the verdicts at the moments that a file lists as {name, piece, time}.
fn practical_sample(args: &Args) -> Result<(), String> {
    use harmo::bench::practical_sample::{Draw, Moment, places_at, sample};
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let (pieces, config) = (load(args, &sets)?, eval_config(args)?);
    let places = match args.value("at") {
        Some(path) => {
            let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
            let moments: Vec<Moment> = serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))?;
            places_at(&pieces, &rules, &config, &moments)
        }
        None => {
            let count = args.number("count")?.unwrap_or(16.0) as usize;
            let seed = args.number("seed")?.unwrap_or(1.0) as u64;
            let draw = match (args.has("trials"), args.has("alternatives")) {
                (true, _) => Draw::Trials,
                (_, true) => Draw::Alternatives,
                _ => Draw::Verdicts,
            };
            sample(&pieces, &rules, &config, (draw, count, seed), args.value("only"))
        }
    };
    println!("{}", serde_json::to_string_pretty(&places).map_err(|e| e.to_string())?);
    Ok(())
}

fn probe_lost(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    if args.has("facts") {
        for pair in harmo::bench::probe_lost_facts::probe(&pieces, &rules, &config) {
            println!("{}", serde_json::to_string(&pair).map_err(|e| e.to_string())?);
        }
        return Ok(());
    }
    let counts = harmo::bench::probe_lost::probe(&pieces, &rules, &config);
    let share = |part: u64, whole: u64| 100.0 * part as f64 / whole.max(1) as f64;
    println!("frames labelled: {}", counts.frames);
    println!(
        "an acceptable alternative lost, the first reading the same: {:.2}%",
        share(counts.lost, counts.frames)
    );
    println!("  of which held by no hypothesis two bars on: {:.1}%", share(counts.absent, counts.lost));
    println!("no acceptable reading held two bars on: {:.2}%", share(counts.none_held, counts.frames));
    println!(
        "no acceptable reading offered two quarter notes on: {:.2}%",
        share(counts.none_offered_early, counts.frames)
    );
    println!("{}", serde_json::to_string(&counts).map_err(|e| e.to_string())?);
    Ok(())
}

fn probe_recovery(args: &Args) -> Result<(), String> {
    use harmo::bench::probe_recovery::{BAND, probe};
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let recovery = probe(&load(args, &sets)?, &rules, &config);
    println!("gap from      held   recovered  share");
    for (band, (&held, &recovered)) in recovery.held.iter().zip(&recovery.recovered).enumerate() {
        let share = 100.0 * recovered as f64 / held.max(1) as f64;
        println!("{:8.1} {held:9} {recovered:11} {share:6.2}%", band as f32 * BAND);
    }
    println!("rank  mean gap  hypotheses");
    for (rank, (sum, count)) in
        recovery.rank_gaps.iter().enumerate().filter(|(r, _)| (r + 1) % 10 == 0 || *r == 0)
    {
        println!("{:4} {:9.2} {count:11}", rank + 1, sum / (*count).max(1) as f64);
    }
    Ok(())
}

fn probe_ranked_low(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(catalog_with_oracle(args), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    if args.has("contrast") {
        let form = match args.value("form") {
            Some(path) => {
                let mut overrides = load_overrides(args)?;
                overrides.extend(harmo_form_overrides(path)?);
                Some(RuleSet::new(default_rules(), &overrides)?)
            }
            None => None,
        };
        for record in harmo::bench::probe_ranked_low_contrast::probe(&pieces, &rules, form.as_ref(), &config)
        {
            println!("{}", serde_json::to_string(&record).map_err(|e| e.to_string())?);
        }
        return Ok(());
    }
    for record in harmo::bench::probe_ranked_low::probe(&pieces, &rules, &config) {
        println!("{}", serde_json::to_string(&record).map_err(|e| e.to_string())?);
    }
    Ok(())
}

/// Reads a trial's weights and parameters, one JSON object of rule ids and parameter keys, on top of
/// those of `--weights` and `--params`.
fn harmo_form_overrides(path: &str) -> Result<harmo::engine::ruleset::Weights, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("{path}: {e}"))
}

fn probe_cadences(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    if args.has("lone") {
        for site in harmo::bench::probe_lone::probe(&pieces, &rules, &config) {
            println!("{}", serde_json::to_string(&site).map_err(|e| e.to_string())?);
        }
        return Ok(());
    }
    for site in harmo::bench::probe_cadences::probe(&pieces, &rules, &config) {
        println!("{}", serde_json::to_string(&site).map_err(|e| e.to_string())?);
    }
    Ok(())
}

/// How much the oracle adds for each slice read as the expert reads it, when `probe-fit` finds the expert's path.
const FIT_ORACLE_WEIGHT: f64 = 100.0;

fn probe_fit(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let overrides = load_overrides(args)?;
    let base = RuleSet::new(default_rules(), &overrides)?;
    let weight = args.number("oracle-weight")?.unwrap_or(FIT_ORACLE_WEIGHT) as f32;
    let constrained = with_full_oracle(&overrides, weight)?;
    let cost = args.number("cost")?.map(|cost| with_full_oracle(&overrides, -cost as f32)).transpose()?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    let top = cost.as_ref().unwrap_or(&base);
    let rules = harmo::bench::fit_totals::FitRules { base: &base, top, constrained: &constrained };
    for record in harmo::bench::fit_totals::probe(&pieces, rules, &config) {
        println!("{}", serde_json::to_string(&record).map_err(|e| e.to_string())?);
    }
    Ok(())
}

/// Returns the rules with the oracle's `full` mode added at `weight` for each slice read as the expert reads it.
fn with_full_oracle(overrides: &harmo::engine::ruleset::Weights, weight: f32) -> Result<RuleSet, String> {
    let mut catalog = default_rules();
    catalog.extend_from_slice(harmo::bench::oracle::rules_for("full"));
    let mut with_oracle = overrides.clone();
    with_oracle.insert("probe.oracle_cadence".to_string(), weight);
    RuleSet::new(catalog, &with_oracle)
}

fn differences(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(catalog_with_oracle(args), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    let differences = differences_summary::find_differences(&pieces, &rules, &config);
    let summaries = differences_summary::summarize(&differences, &sets);
    let saved = alternatives_run::save(&differences, now())?;
    match (args.has("ranked-first"), args.has("json")) {
        (true, true) => println!("{}", serde_json::to_string_pretty(&summaries).map_err(|e| e.to_string())?),
        (true, false) => print_report(&summaries),
        (false, true) => {
            let offered: Vec<_> = summaries.iter().map(OfferedSetDifferences::of).collect();
            println!("{}", serde_json::to_string_pretty(&offered).map_err(|e| e.to_string())?)
        }
        (false, false) => print_offered_report(&summaries, config.settled_lag),
    }
    if let Some(previous) = args.value("compare") {
        alternatives_run::print_comparison(
            &summaries,
            &differences,
            &alternatives_run::load(Path::new(previous))?,
        );
    }
    eprintln!("saved the alternatives of each piece to {}", saved.display());
    Ok(())
}

/// Runs the standard benchmark and lists the differences from the experts, and writes RESULTS.md.
fn results(args: &Args) -> Result<(), String> {
    let started = Instant::now();
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = EvalConfig { measure_cadences: true, ..eval_config(args)? };
    let names = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let bench_sets = expand_sets(&names(&["test", "agreement", "tune", "agreement-tune"]), &[]);
    let compared_sets = expand_sets(&names(&["tune", "agreement-tune"]), &[]);
    let (pieces, failures) = load_with_failures(args, &bench_sets)?;
    for (id, why) in &failures {
        eprintln!("left out {id}: {why}");
    }
    let results = evaluate(&pieces, &rules, &config);
    let sets = report::summarize(&results, &bench_sets).into_iter().filter(|s| s.name != "all").collect();
    let closure = closure_intervals::closure_tables(&results);
    let compared: Vec<_> =
        pieces.into_iter().filter(|p| p.sets.iter().any(|s| compared_sets.contains(s))).collect();
    let differences = differences_summary::summarize(
        &differences_summary::find_differences(&compared, &rules, &config),
        &compared_sets,
    );
    let record = ResultsRecord {
        sets,
        differences,
        closure,
        judged: harmo::results::judged::load(Path::new(harmo::results::judged::ESTIMATE_PATH)),
    };
    let path = args.value("out").unwrap_or("RESULTS.md");
    std::fs::write(path, render(&record)?).map_err(|e| format!("{path}: {e}"))?;
    println!("wrote {path} in {:.1}s", started.elapsed().as_secs_f64());
    Ok(())
}

fn sweep(args: &Args) -> Result<(), String> {
    let spec_path = args.positional(0).ok_or(USAGE)?;
    let text = std::fs::read_to_string(spec_path).map_err(|e| format!("{spec_path}: {e}"))?;
    let mut spec: SweepSpec = serde_json::from_str(&text).map_err(|e| format!("{spec_path}: {e}"))?;
    spec.sets = expand_sets(&spec.sets, &[]);
    let config = eval_config(args)?;
    let pieces = load(args, &spec.sets)?;
    let started = Instant::now();
    let mut progress = |done: usize, total: usize, result: &harmo::bench::sweep::SweepResult| {
        let elapsed = started.elapsed().as_secs_f64();
        println!("[{done}/{total} {elapsed:.1}s] objective {:.4}  {:?}", result.objective, result.weights);
    };
    let results = run_sweep(&spec, &default_rules(), &pieces, &config, &mut progress)?;
    println!("\nbest settings:");
    for result in results.iter().take(10) {
        println!("{:.4}  {:?}", result.objective, result.weights);
    }
    let path = PathBuf::from(format!("runs/sweep-{}.json", now()));
    let text = serde_json::to_string_pretty(&results).map_err(|e| e.to_string())?;
    std::fs::create_dir_all("runs").map_err(|e| e.to_string())?;
    std::fs::write(&path, text).map_err(|e| e.to_string())?;
    println!("saved {}", path.display());
    Ok(())
}

fn load(args: &Args, sets: &[String]) -> Result<Vec<BenchPiece>, String> {
    load_with_failures(args, sets).map(|(pieces, _)| pieces)
}

/// Loads the pieces of the given sets, and also returns the ids of those that failed, with the reason.
fn load_with_failures(args: &Args, sets: &[String]) -> Result<(Vec<BenchPiece>, Vec<LoadFailure>), String> {
    let manifest = Manifest::load(Path::new(args.value("data").unwrap_or("data")))?;
    let mut selected = manifest.select(sets);
    if let Some(path) = args.value("pieces") {
        let ids = read_piece_ids(path)?;
        selected.retain(|p| ids.contains(&p.id));
    }
    if let Some(limit) = args.number("limit")? {
        selected.truncate(limit as usize);
    }
    let started = Instant::now();
    let (pieces, errors) = load_pieces(&manifest, &selected);
    for (id, error) in &errors {
        eprintln!("could not load {id}: {error}");
    }
    eprintln!(
        "loaded {} pieces in {:.2}s ({} failed)",
        pieces.len(),
        started.elapsed().as_secs_f64(),
        errors.len()
    );
    Ok((pieces, errors))
}

/// Reads a file of piece ids, one to a line.
fn read_piece_ids(path: &str) -> Result<std::collections::HashSet<String>, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    Ok(text.lines().map(str::trim).filter(|l| !l.is_empty()).map(String::from).collect())
}

/// Expands the aliases "test", "dev" and "tune" into a set and its per-corpus subsets.
fn expand_sets(names: &[String], default: &[&str]) -> Vec<String> {
    let names: Vec<String> =
        if names.is_empty() { default.iter().map(|s| s.to_string()).collect() } else { names.to_vec() };
    let with_subsets = |set: &str, subsets: &[&[&str]]| {
        let subsets = subsets.iter().flat_map(|group| group.iter()).map(|s| format!("{set}-{s}"));
        std::iter::once(set.to_string()).chain(subsets).collect::<Vec<_>>()
    };
    let expand = |name: &String| match name.as_str() {
        "test" => with_subsets("anet-test", &[ANET_MODULES]),
        "dev" => with_subsets("anet-validation", &[ANET_MODULES]),
        "tune" => with_subsets("tune", &[ANET_MODULES, OTHER_CATEGORIES]),
        _ => vec![name.clone()],
    };
    names.iter().flat_map(expand).collect()
}

fn eval_config(args: &Args) -> Result<EvalConfig, String> {
    if args.has("detail") && args.positional(0).is_some_and(|value| value.parse::<f64>().is_ok()) {
        return Err("--detail takes no value".into());
    }
    let defaults = EvalConfig::default();
    let number = |name: &str, default: f64| args.number(name).map(|n| n.unwrap_or(default));
    let offer_margin = number("offer-margin", defaults.offer_margin as f64)?;
    Ok(EvalConfig {
        engine: Config {
            beam_width: number("beam", defaults.engine.beam_width as f64)? as usize,
            beam_margin: number("beam-margin", defaults.engine.beam_margin as f64)? as f32,
            each_key: number("each-key", defaults.engine.each_key as u8 as f64)? != 0.0,
            hearings_per_key: number("hearings-per-key", defaults.engine.hearings_per_key as f64)? as usize,
            chord_hypothesis_width: number("chord-hypotheses", defaults.engine.chord_hypothesis_width as f64)?
                as usize,
            candidate_limit: number("candidates", defaults.engine.candidate_limit as f64)? as usize,
            record_pruning: false,
            chord_parents: number("chord-parents", defaults.engine.chord_parents as f64)? as usize,
            chord_parent_kind: match number(
                "chord-parent-detail",
                is_detail(defaults.engine.chord_parent_kind),
            )? {
                0.0 => RivalKind::Reading,
                _ => RivalKind::Detail,
            },
            history_parents: number("history-parents", defaults.engine.history_parents as f64)? as usize,
            history_window: number("history-window", defaults.engine.history_window)?,
            history_function: number("history-function", defaults.engine.history_function as u8 as f64)?
                != 0.0,
            history_parent_kind: match number(
                "history-parent-detail",
                is_detail(defaults.engine.history_parent_kind),
            )? {
                0.0 => RivalKind::Reading,
                _ => RivalKind::Detail,
            },
            history_parent_margin: number("history-parent-margin", 0.0)? as f32,
            hearing_parent_margin: number(
                "hearing-parent-margin",
                defaults.engine.hearing_parent_margin as f64,
            )? as f32,
            near_copies: number("near-copies", 0.0)? != 0.0,
            plausible_key_margin: number("plausible-key-margin", 0.0)? as f32,
            plausible_chord_margin: number("plausible-chord-margin", 0.0)? as f32,
            deferred_charge: harmo::engine::deferred_charge::DeferredCharge {
                horizon: number("defer-change", 0.0)?,
                departures: args.has("defer-departures"),
            },
            ..defaults.engine
        },
        offer_count: number("offer-count", defaults.offer_count as f64)? as usize,
        offer_margin: offer_margin as f32,
        offer_lag: number("offer-lag", defaults.offer_lag)?,
        settled_lag: number("settled-lag", defaults.settled_lag)?,
        timing_tolerance: number("timing-tolerance", defaults.timing_tolerance)?,
        detail_limit: number("detail-limit", defaults.detail_limit)?,
        pivot_limit: number("pivot-limit", defaults.pivot_limit)?,
        equivalences: equivalences(args)?,
        measure_offer_delays: args.has("offer-delays"),
        key_offer_margin: number("key-offer-margin", defaults.key_offer_margin as f64)? as f32,
        chord_offer_margin: number("chord-offer-margin", defaults.chord_offer_margin as f64)? as f32,
        numeral_offer_margin: number("numeral-offer-margin", defaults.numeral_offer_margin as f64)? as f32,
        interpretive_margin: number("interpretive-margin", defaults.interpretive_margin as f64)? as f32,
        measure_calibration: args.has("calibration"),
        measure_cadences: args.has("cadences"),
        ..defaults
    })
}

/// Returns every equivalence except those named by `--without-equivalence`.
fn equivalences(args: &Args) -> Result<Equivalences, String> {
    let without = |set: Equivalences, name: &String| {
        let credit =
            Credit::named(name).ok_or(format!("--without-equivalence: no equivalence named {name}"))?;
        Ok(set.without(credit))
    };
    args.values("without-equivalence").iter().try_fold(Equivalences::ALL, without)
}

/// Returns 1 for the `Detail` kind and 0 for the `Reading` kind, as the command line and runs give it.
fn is_detail(kind: RivalKind) -> f64 {
    (kind == RivalKind::Detail) as u8 as f64
}

fn settings_of(config: &EvalConfig) -> std::collections::BTreeMap<String, f64> {
    [
        ("beam", config.engine.beam_width as f64),
        ("beam_margin", config.engine.beam_margin as f64),
        ("each_key", config.engine.each_key as u8 as f64),
        ("hearings_per_key", config.engine.hearings_per_key as f64),
        ("chord_hypotheses", config.engine.chord_hypothesis_width as f64),
        ("candidates", config.engine.candidate_limit as f64),
        ("chord_parents", config.engine.chord_parents as f64),
        ("chord_parent_detail", is_detail(config.engine.chord_parent_kind)),
        ("history_parents", config.engine.history_parents as f64),
        ("history_window", config.engine.history_window),
        ("history_parent_detail", is_detail(config.engine.history_parent_kind)),
        ("history_parent_margin", config.engine.history_parent_margin as f64),
        ("hearing_parent_margin", config.engine.hearing_parent_margin as f64),
        ("near_copies", config.engine.near_copies as u8 as f64),
        ("plausible_key_margin", config.engine.plausible_key_margin as f64),
        ("plausible_chord_margin", config.engine.plausible_chord_margin as f64),
        ("offer_count", config.offer_count as f64),
        ("offer_margin", config.offer_margin as f64),
        ("offer_lag", config.offer_lag),
        ("settled_lag", config.settled_lag),
        ("key_offer_margin", config.key_offer_margin as f64),
        ("chord_offer_margin", config.chord_offer_margin as f64),
        ("numeral_offer_margin", config.numeral_offer_margin as f64),
        ("interpretive_margin", config.interpretive_margin as f64),
        ("timing_tolerance", config.timing_tolerance),
        ("detail_limit", config.detail_limit),
        ("pivot_limit", config.pivot_limit),
        ("defer_change", config.engine.deferred_charge.horizon),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_string(), v))
    .chain(without_equivalences(config))
    .collect()
}

/// Names the equivalences switched off, as settings with the value 1.
fn without_equivalences(config: &EvalConfig) -> impl Iterator<Item = (String, f64)> + '_ {
    let is_off = |e: &Credit| !config.equivalences.contains(*e);
    EQUIVALENCES.into_iter().filter(is_off).map(|e| (format!("without_equivalence_{}", e.name()), 1.0))
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}
