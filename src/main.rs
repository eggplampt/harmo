//! Command-line entry point: `harmo analyze | view | bench | diagnose | results | sweep | inspect | labelfit | rules`.

use harmo::bench::equivalence::{Credit, EQUIVALENCES, Equivalences};
use harmo::bench::manifest::Manifest;
use harmo::bench::report::{self, RunRecord};
use harmo::bench::report_headline::{DETAIL, Headline, print_headline, print_order_share};
use harmo::bench::report_surface::print_surface;
use harmo::bench::runner::PieceResult;
use harmo::bench::runner::{BenchPiece, EvalConfig, evaluate, load_pieces};
use harmo::bench::sweep::{SweepSpec, run_sweep};
use harmo::bench::{
    bootstrap, bootstrap_coverage, bootstrap_delay, bootstrap_peer, bootstrap_stability, bootstrap_surface,
    cadence_summary, closure_intervals, phrase_summary,
};
use harmo::bench::{report_committed_key, report_key_status, report_offer_delay};
use harmo::cli_args::Args;
use harmo::cli_overrides::load_overrides;
use harmo::diagnose::report_text::print_report;
use harmo::diagnose::summary as diagnosis;
use harmo::engine::chord_hooks::RivalKind;
use harmo::engine::key_reserve::{KeyReserve, ReserveMode};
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
  harmo bench [--set NAME]... [--label TEXT] [--compare RUN.json] [--limit N] [--cadences] [--calibration] [--detail]
  harmo diagnose [--set NAME]... [--json] [--limit N]
  harmo results [--out FILE] [--limit N]
  harmo sweep <sweep.json> [--limit N]
  harmo inspect <piece-id> [--analyst NAME]
  harmo probe-succession [--set NAME]... [--embellish]
  harmo probe-bass [--set NAME]... [--disagreements] [--progressive] [--json]
  harmo probe-figures [--set NAME]... [--beat metric|quarter] [--seventh entry|beat]
  harmo probe-practice [--set NAME]... [--second]
  harmo probe-splice [--set NAME]... [--json]
  harmo probe-dominant [--set NAME]...
  harmo probe-runs [--set NAME]...
  harmo probe-fit [--set NAME]... [--oracle-weight X] [--cost X]
  harmo probe-nested-keys [--set NAME]...
  harmo probe-cadences [--set NAME]... [--lone]
  harmo probe-lost [--set NAME]...
  harmo probe-ranked-low [--set NAME]... [--contrast [--form FILE]]
  harmo probe-key-timing [--set NAME]... [--json]
  harmo probe-area-evidence [--set NAME]... [--json]
  harmo probe-spoils [--set NAME]... [--final | --blame]
  harmo probe-offers [--set NAME]...
  harmo review [--set NAME]... --out DIR [--seed N] [--items N]
  harmo review --score DIR --verdicts FILE.json [--verdicts FILE.json]...
  harmo practical-sample [--set NAME]... [--count N] [--seed N] [--trials | --alternatives [--only RULE]] | --at PLACES.json
  harmo labelfit [--set NAME]... [--piece TEXT [--measures A-B]] [--min-gain FRAMES] [--top N] [--json]
  harmo rules
common options: --data DIR (default: data) --pieces FILE (only the pieces whose ids it lists, one to a line)
  --beam N --chord-hypotheses N --candidates N
  --key-parents N (new segments also open after the best hypothesis in up to N - 1 other keys)
  --key-parent-detail 0|1 (whether those segments are held beside the beam at another level of detail)
  --detail-width N --detail-chords N --detail-nested 0|1 (hypotheses held beside the beam at another level
    of detail, the chord hypotheses they may read, and whether they open after their own rivals)
  --key-reserve 0|1|2 [--key-reserve-margin X] (round 22 probe: also hold beside the beam the best
    hypothesis in each key, within X of the best, or at any gap if X is 0; 2 also lets those compete in the ranking at the end)
  --detail-ranked 0|1 (whether those hypotheses also compete in the ranking at the piece's end)
  --offer-count N --offer-margin X --offer-lag QUARTERS
  --settled-lag QUARTERS (bench: how long after each moment the readings offered are judged for the
    figures that decide whether a change is kept, 8 by default)
  --figure-offers 0|1|2|3 (round 30: add to the chords offered the figure heard at the beat inside
    the harmony ranked first, the default 1; 0 none; 2 inside the two best-scoring harmonies; 3 the first-ranked harmony's within
    the limit on chords)
  --offer-filter 0..11 (rounds 31 to 33: leave out of the joint list an alternative whose seventh its
    segment has not heard (1), that has not heard more of its root, third and seventh than the first reading (2),
    that differs in key and chord from every reading before it (3), 2 or 3 (4), as 2 with the root and seventh alone (5),
    or 5 or held across a change of chord and bass that the first reading hears (6); 7 and 8, 1 and 5 with the
    reading left out keeping its place; 9, 7 where the first reading is the same triad in the same key; 10, the
    default, 7 where the alternative adds an unheard seventh to the first reading's triad, in any key; 11, 7 where
    the alternative has the first reading's root; 0 none)
  --related-key-offers 0..9 (round 38: also offer, whatever its score gap, a reading of the first reading's chord
    in a closely related key: tonicized against modulated, relative or parallel. 9, the default: the best one
    tonicized against modulated, where nothing else is offered within the margin; 8, the best in any of the three; 7, every one there; 1, every one, by score; 2, 1 within a gap
    of 4; 3, 1 for tonicized against modulated or parallel only; 4, 1 listed right after the first; 5, 4 with the
    relations of 3; 6, 4 in the places left free; 0 none)
  --key-offer-margin X --chord-offer-margin X --numeral-offer-margin X (the margins of readings
    offered one layer at a time) --interpretive-margin X (the margin within which another
    reading marks a span as open to interpretation)
  --offer-delays (bench: also measure how soon each expert reading is first offered, saved in the run)
  --calibration (bench: also measure how often a reading below the best is an expert's, by its score gap, saved in the run)
  --timing-tolerance QUARTERS (how far the full eq measure looks for a shifted label)
  --detail-limit QUARTERS (the longest brief chord that full eq's level-of-detail equivalence credits)
  --pivot-limit QUARTERS (the farthest apart two readings may write one change of key for full eq's pivot equivalence)
  --without-equivalence NAME (repeatable: leave one of full eq's equivalences out, such as bass)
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
        Some("bench") => bench(&args),
        Some("diagnose") => diagnose(&args),
        Some("probe-bass") => probe_bass(&args),
        Some("probe-evidence") => probe_evidence(&args),
        Some("probe-figures") => probe_figures(&args),
        Some("probe-line-origins") => probe_line_origins(&args),
        Some("probe-practice") => probe_practice(&args),
        Some("review") => review(&args),
        Some("practical-sample") => practical_sample(&args),
        Some("probe-oracle") => probe_oracle(&args),
        Some("probe-syntax") => probe_syntax(&args),
        Some("probe-succession") => probe_succession(&args),
        Some("probe-splice") => probe_splice(&args),
        Some("probe-dominant") => probe_dominant(&args),
        Some("probe-runs") => probe_runs(&args),
        Some("probe-fit") => probe_fit(&args),
        Some("probe-nested-keys") => probe_nested_keys(&args),
        Some("probe-cadences") => probe_cadences(&args),
        Some("probe-lost") => probe_lost(&args),
        Some("probe-ranked-low") => probe_ranked_low(&args),
        Some("probe-key-timing") => probe_key_timing(&args),
        Some("probe-area-evidence") => probe_area_evidence(&args),
        Some("probe-spoils") => probe_spoils(&args),
        Some("probe-offers") => probe_offers(&args),
        Some("results") => results(&args),
        Some("sweep") => sweep(&args),
        Some("inspect") => load_overrides(&args).and_then(|w| harmo::cli_inspect::run(&args, &w)),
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

/// Prints the cadence and phrase figures, with their changes from the previous run.
fn print_cadences(results: &[PieceResult], previous: Option<&RunRecord>) {
    cadence_summary::print_cadences(&cadence_summary::summarize_cadences(results));
    phrase_summary::print_phrases(&phrase_summary::summarize_phrases(results));
    closure_intervals::print_closure(&closure_intervals::closure_tables(results));
    if let Some(previous) = previous {
        closure_intervals::print_closure_changes(results, previous);
    }
}

/// Prints every figure of `bench` in full: exact match, expert agreement, the listener's figures,
/// and the practical verdicts, with their changes from the previous run.
fn print_detail(sets_summary: &[report::SetRecord], results: &[PieceResult], previous: Option<&RunRecord>) {
    report::print_accuracy(sets_summary, previous);
    report::print_equivalence_credits(sets_summary);
    if let Some(previous) = previous {
        bootstrap::print_intervals(sets_summary, results, previous);
    }
    report::print_agreement(sets_summary);
    report::print_listener(sets_summary);
    report_offer_delay::print_offer_delays(sets_summary);
    report_key_status::print_key_status(sets_summary);
    report_committed_key::print_committed_keys(sets_summary, results);
    print_surface(sets_summary);
    harmo::bench::report_practical::print_practical(sets_summary);
    if let Some(previous) = previous {
        println!();
        bootstrap_coverage::print_coverage_intervals(sets_summary, results, previous);
        bootstrap_coverage::print_layer_coverage_intervals(sets_summary, results, previous);
        bootstrap_surface::print_surface_intervals(sets_summary, results, previous);
        harmo::bench::bootstrap_practical::print_practical_intervals(sets_summary, results, previous);
        harmo::bench::bootstrap_offered::print_offered_intervals(sets_summary, results, previous);
        bootstrap_stability::print_stability_intervals(sets_summary, results, previous);
        bootstrap_peer::print_peer_intervals(sets_summary, results, previous);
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
    catalog
}

fn probe_oracle(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let base = RuleSet::new(default_rules(), &Default::default())?;
    let mode = args.value("oracle").unwrap_or("cadence");
    let mut catalog = default_rules();
    catalog.extend_from_slice(harmo::bench::oracle::rules_for(mode));
    let probe = RuleSet::new(catalog, &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    let tally = if harmo::bench::oracle_boundary::is_boundary_mode(mode) {
        harmo::bench::oracle_boundary_tally::tally(&pieces, (&base, &probe), &config)
    } else {
        harmo::bench::oracle_retrospection::retrospection(&pieces, (&base, &probe), &config)
    };
    println!("{}", serde_json::to_string_pretty(&tally).map_err(|e| e.to_string())?);
    Ok(())
}

fn probe_bass(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    if args.has("progressive") {
        let counts = harmo::bench::probe_bass_progressive::probe(&pieces, &rules, &config);
        for ((corpus, class), frames) in counts {
            println!("{corpus}\t{class}\t{frames}");
        }
        return Ok(());
    }
    let manifest = Manifest::load(Path::new(args.value("data").unwrap_or("data")))?;
    let records = if args.has("disagreements") {
        harmo::bench::probe_bass_disagreement::probe(&pieces, &rules, &config, &manifest)
    } else {
        harmo::bench::probe_bass::probe(&pieces, &rules, &config, &manifest)
    };
    if args.has("json") {
        for record in &records {
            println!("{}", serde_json::to_string(record).map_err(|e| e.to_string())?);
        }
    } else {
        print!("{}", harmo::bench::probe_bass_report::report(&records));
    }
    Ok(())
}

fn probe_figures(args: &Args) -> Result<(), String> {
    use harmo::bench::probe_figures_reading::{BeatUnit, FigureVariant, SeventhReading};
    let beat = match args.value("beat").unwrap_or("metric") {
        "metric" => BeatUnit::Metric,
        "quarter" => BeatUnit::Quarter,
        other => return Err(format!("unknown --beat {other}: use metric or quarter")),
    };
    let seventh = match args.value("seventh").unwrap_or("entry") {
        "entry" => SeventhReading::FromEntry,
        "beat" => SeventhReading::EachBeat,
        other => return Err(format!("unknown --seventh {other}: use entry or beat")),
    };
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let names = args.values("set");
    let names = if names.is_empty() { vec!["tune".to_string(), "agreement-tune".to_string()] } else { names };
    for name in names {
        let pieces = load(args, &expand_sets(std::slice::from_ref(&name), &[]))?;
        let counts =
            harmo::bench::probe_figures::probe(&pieces, &rules, &config, FigureVariant { beat, seventh });
        println!("{}", harmo::bench::probe_figures_report::report(&name, &counts));
    }
    Ok(())
}

fn probe_evidence(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    for region in harmo::bench::probe_evidence::probe(&pieces, &rules, &config) {
        println!("{}", serde_json::to_string(&region).map_err(|e| e.to_string())?);
    }
    Ok(())
}

fn probe_line_origins(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    for origin in harmo::diagnose::line_origins::probe(&pieces, &rules, &config) {
        println!("{}", serde_json::to_string(&origin).map_err(|e| e.to_string())?);
    }
    Ok(())
}

fn review(args: &Args) -> Result<(), String> {
    if args.has("score") {
        return harmo::cli_review::score(args);
    }
    let sets = expand_sets(&args.values("set"), &["agreement-tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    harmo::cli_review::write(args, &load(args, &sets)?, &rules, &eval_config(args)?)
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

fn probe_practice(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    let second = args.has("second");
    for instance in harmo::bench::probe_practice::probe(&pieces, &rules, &config, second) {
        println!("{}", serde_json::to_string(&instance).map_err(|e| e.to_string())?);
    }
    Ok(())
}

fn probe_syntax(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    for piece in harmo::bench::probe_syntax::probe(&pieces, &rules, &config) {
        println!("{}", serde_json::to_string(&piece).map_err(|e| e.to_string())?);
    }
    Ok(())
}

fn probe_succession(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    if args.has("embellish") {
        let profiles = harmo::bench::probe_succession_embellish::probe(&pieces, &rules, &config);
        print!("{}", harmo::bench::probe_succession_embellish_report::report(&profiles));
        return Ok(());
    }
    let agreed = sets.iter().all(|s| s.starts_with("agreement"));
    let sites = harmo::bench::probe_succession::probe(&pieces, &rules, &config, agreed);
    print!("{}", harmo::bench::probe_succession_report::report(&sites));
    Ok(())
}

fn probe_splice(args: &Args) -> Result<(), String> {
    let named = args.values("set");
    let named = if named.is_empty() { vec!["tune".to_string(), "agreement-tune".to_string()] } else { named };
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &expand_sets(&named, &[]))?;
    let records = harmo::diagnose::splice_probe::probe(&pieces, &rules, &config);
    if args.has("json") {
        for record in &records {
            println!("{}", serde_json::to_string(record).map_err(|e| e.to_string())?);
        }
    } else {
        print!("{}", harmo::diagnose::splice_report::report(&records, &named, &rules));
    }
    Ok(())
}

fn probe_dominant(args: &Args) -> Result<(), String> {
    let named = args.values("set");
    let named = if named.is_empty() { vec!["tune".to_string(), "agreement-tune".to_string()] } else { named };
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &expand_sets(&named, &[]))?;
    if args.has("substitute") {
        for record in harmo::diagnose::dominant_probe::probe_substitutions(&pieces, &rules, &config) {
            println!("{}", serde_json::to_string(&record).map_err(|e| e.to_string())?);
        }
        return Ok(());
    }
    for record in harmo::diagnose::dominant_probe::probe(&pieces, &rules, &config) {
        println!("{}", serde_json::to_string(&record).map_err(|e| e.to_string())?);
    }
    Ok(())
}

fn probe_lost(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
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

fn probe_ranked_low(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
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

fn probe_runs(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    for record in harmo::diagnose::label_runs_probe::probe(&pieces, &rules, &config) {
        println!("{}", serde_json::to_string(&record).map_err(|e| e.to_string())?);
    }
    Ok(())
}

fn probe_offers(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    for record in harmo::bench::probe_offers::probe(&pieces, &rules, &config) {
        println!("{}", serde_json::to_string(&record).map_err(|e| e.to_string())?);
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

fn probe_nested_keys(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["agreement-tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let pieces = load(args, &sets)?;
    use harmo::diagnose::nested_keys_probe::{print, probe};
    print(&probe(&pieces, &rules, &eval_config(args)?));
    Ok(())
}

fn probe_key_timing(args: &Args) -> Result<(), String> {
    use harmo::diagnose::key_timing_report::{print_by_set, print_set};
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let pieces = load(args, &sets)?;
    let timings = harmo::diagnose::key_timing::probe(&pieces, &rules, &eval_config(args)?);
    if args.has("json") {
        let runs = timings.iter().flat_map(|t| t.runs.iter().map(serde_json::to_string));
        let peers = timings.iter().flat_map(|t| t.peer.iter().flatten());
        let peers = peers.map(|b| serde_json::to_string(&serde_json::json!({ "boundary": b })));
        for line in runs.chain(peers) {
            println!("{}", line.map_err(|e| e.to_string())?);
        }
        return Ok(());
    }
    for name in sets.iter().filter(|name| !sets.iter().any(|other| name.starts_with(&format!("{other}-")))) {
        print_set(&timings.iter().filter(|t| t.sets.contains(name)).collect::<Vec<_>>(), name);
    }
    print_by_set(&timings, &sets);
    Ok(())
}

fn probe_area_evidence(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let pieces = load(args, &sets)?;
    let passages = harmo::diagnose::area_evidence::probe(&pieces, &rules, &eval_config(args)?);
    if args.has("json") {
        for passage in &passages {
            println!("{}", serde_json::to_string(passage).map_err(|e| e.to_string())?);
        }
        return Ok(());
    }
    let labeled = pieces.iter().map(|p| p.analyses[0].1.iter().flatten().count() as u64).sum();
    harmo::diagnose::area_evidence_report::print(&passages, labeled);
    Ok(())
}

fn probe_spoils(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let pieces = load(args, &sets)?;
    if args.has("blame") {
        for stretch in harmo::diagnose::blame_probe::probe(&pieces, &rules, &eval_config(args)?) {
            println!("{}", serde_json::to_string(&stretch).map_err(|e| e.to_string())?);
        }
        return Ok(());
    }
    if args.has("final") {
        for switch in harmo::diagnose::spoil_final::probe(&pieces, &rules, &eval_config(args)?) {
            println!("{}", serde_json::to_string(&switch).map_err(|e| e.to_string())?);
        }
        return Ok(());
    }
    for slice in harmo::diagnose::spoil_probe::probe(&pieces, &rules, &eval_config(args)?) {
        println!("{}", serde_json::to_string(&slice).map_err(|e| e.to_string())?);
    }
    Ok(())
}

fn diagnose(args: &Args) -> Result<(), String> {
    let sets = expand_sets(&args.values("set"), &["tune"]);
    let rules = RuleSet::new(catalog_with_oracle(args), &load_overrides(args)?)?;
    let config = eval_config(args)?;
    let pieces = load(args, &sets)?;
    let diagnoses = diagnosis::diagnose_pieces(&pieces, &rules, &config);
    let summaries = diagnosis::summarize(&diagnoses, &sets);
    if args.has("json") {
        println!("{}", serde_json::to_string_pretty(&summaries).map_err(|e| e.to_string())?);
    } else {
        print_report(&summaries);
    }
    Ok(())
}

/// Runs the standard benchmark and diagnosis, and writes RESULTS.md.
fn results(args: &Args) -> Result<(), String> {
    let started = Instant::now();
    let rules = RuleSet::new(default_rules(), &load_overrides(args)?)?;
    let config = EvalConfig { measure_cadences: true, ..eval_config(args)? };
    let names = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let bench_sets = expand_sets(&names(&["test", "agreement", "tune", "agreement-tune"]), &[]);
    let diagnose_sets = expand_sets(&names(&["tune", "agreement-tune"]), &[]);
    let (pieces, failures) = load_with_failures(args, &bench_sets)?;
    for (id, why) in &failures {
        eprintln!("left out {id}: {why}");
    }
    let results = evaluate(&pieces, &rules, &config);
    let accuracy = report::summarize(&results, &bench_sets).into_iter().filter(|s| s.name != "all").collect();
    let closure = closure_intervals::closure_tables(&results);
    let diagnosed: Vec<_> =
        pieces.into_iter().filter(|p| p.sets.iter().any(|s| diagnose_sets.contains(s))).collect();
    let diagnoses =
        diagnosis::summarize(&diagnosis::diagnose_pieces(&diagnosed, &rules, &config), &diagnose_sets);
    let record = ResultsRecord {
        accuracy,
        diagnoses,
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
        return Err("--detail takes no value; the hypotheses held at another level of detail are now set by --detail-width N".into());
    }
    let defaults = EvalConfig::default();
    let number = |name: &str, default: f64| args.number(name).map(|n| n.unwrap_or(default));
    let offer_margin = number("offer-margin", defaults.offer_margin as f64)?;
    Ok(EvalConfig {
        engine: Config {
            beam_width: number("beam", defaults.engine.beam_width as f64)? as usize,
            chord_hypothesis_width: number("chord-hypotheses", defaults.engine.chord_hypothesis_width as f64)?
                as usize,
            candidate_limit: number("candidates", defaults.engine.candidate_limit as f64)? as usize,
            record_pruning: false,
            key_parents: number("key-parents", defaults.engine.key_parents as f64)? as usize,
            key_parent_kind: match number("key-parent-detail", is_detail(defaults.engine.key_parent_kind))? {
                0.0 => RivalKind::Reading,
                _ => RivalKind::Detail,
            },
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
            near_copies: number("near-copies", 0.0)? != 0.0,
            plausible_key_margin: number("plausible-key-margin", 0.0)? as f32,
            plausible_chord_margin: number("plausible-chord-margin", 0.0)? as f32,
            deferred_charge: harmo::engine::deferred_charge::DeferredCharge {
                horizon: number("defer-change", 0.0)?,
                departures: args.has("defer-departures"),
            },
            detail: harmo::engine::search::DetailConfig {
                width: number("detail-width", defaults.engine.detail.width as f64)? as usize,
                chord_width: number("detail-chords", defaults.engine.detail.chord_width as f64)? as usize,
                nested: number("detail-nested", defaults.engine.detail.nested as u8 as f64)? != 0.0,
                ranked: number("detail-ranked", defaults.engine.detail.ranked as u8 as f64)? != 0.0,
            },
            key_reserve: KeyReserve {
                mode: match number("key-reserve", 0.0)? {
                    0.0 => ReserveMode::Off,
                    1.0 => ReserveMode::Beside,
                    _ => ReserveMode::Final,
                },
                margin: match number("key-reserve-margin", 0.0)? {
                    0.0 => f32::INFINITY,
                    margin => margin as f32,
                },
            },
        },
        offer_count: number("offer-count", defaults.offer_count as f64)? as usize,
        figure_offers: args
            .value("figure-offers")
            .map_or(Ok(defaults.figure_offers), harmo::bench::figure_offers::FigureOffers::parse)?,
        offer_filter: args
            .value("offer-filter")
            .map_or(Ok(defaults.offer_filter), harmo::bench::offer_filter::OfferFilter::parse)?,
        related_key_layer: number("related-key-layer", 0.0)? as u8,
        related_key_offers: args.value("related-key-offers").map_or(
            Ok(defaults.related_key_offers),
            harmo::bench::offer_related_keys::RelatedKeyOffers::parse,
        )?,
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
    })
}

/// Returns every equivalence of the full eq measure except those named by `--without-equivalence`.
fn equivalences(args: &Args) -> Result<Equivalences, String> {
    let without = |set: Equivalences, name: &String| {
        let credit =
            Credit::named(name).ok_or(format!("--without-equivalence: no equivalence named {name}"))?;
        Ok(set.without(credit))
    };
    args.values("without-equivalence").iter().try_fold(Equivalences::ALL, without)
}

/// Returns the key reserve's mode as the command line gives it.
fn reserve_mode_number(mode: ReserveMode) -> f64 {
    match mode {
        ReserveMode::Off => 0.0,
        ReserveMode::Beside => 1.0,
        ReserveMode::Final => 2.0,
    }
}

/// Returns the key reserve's margin as the command line gives it, zero for none.
fn reserve_margin_number(margin: f32) -> f64 {
    if margin.is_finite() { margin as f64 } else { 0.0 }
}

/// Returns 1 for the `Detail` kind and 0 for the `Reading` kind, as the command line and runs give it.
fn is_detail(kind: RivalKind) -> f64 {
    (kind == RivalKind::Detail) as u8 as f64
}

fn settings_of(config: &EvalConfig) -> std::collections::BTreeMap<String, f64> {
    [
        ("beam", config.engine.beam_width as f64),
        ("chord_hypotheses", config.engine.chord_hypothesis_width as f64),
        ("candidates", config.engine.candidate_limit as f64),
        ("key_parents", config.engine.key_parents as f64),
        ("key_parent_detail", is_detail(config.engine.key_parent_kind)),
        ("chord_parents", config.engine.chord_parents as f64),
        ("chord_parent_detail", is_detail(config.engine.chord_parent_kind)),
        ("history_parents", config.engine.history_parents as f64),
        ("history_window", config.engine.history_window),
        ("history_parent_detail", is_detail(config.engine.history_parent_kind)),
        ("history_parent_margin", config.engine.history_parent_margin as f64),
        ("near_copies", config.engine.near_copies as u8 as f64),
        ("plausible_key_margin", config.engine.plausible_key_margin as f64),
        ("plausible_chord_margin", config.engine.plausible_chord_margin as f64),
        ("detail", config.engine.detail.width as f64),
        ("detail_chords", config.engine.detail.chord_width as f64),
        ("detail_ranked", config.engine.detail.ranked as u8 as f64),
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
        ("figure_offers", config.figure_offers as u8 as f64),
        ("offer_filter", config.offer_filter as u8 as f64),
        ("related_key_offers", config.related_key_offers as u8 as f64),
        ("defer_change", config.engine.deferred_charge.horizon),
        ("key_reserve", reserve_mode_number(config.engine.key_reserve.mode)),
        ("key_reserve_margin", reserve_margin_number(config.engine.key_reserve.margin)),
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
