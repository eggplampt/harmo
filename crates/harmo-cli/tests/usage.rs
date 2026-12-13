use harmo_cli::usage::USAGE;

/// Returns the commands that `main.rs` dispatches, as written in its `Some("...")` arms.
fn dispatched_commands() -> Vec<String> {
    let main = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/main.rs");
    let text = std::fs::read_to_string(main).unwrap();
    text.split("Some(\"").skip(1).map(|rest| rest.split('"').next().unwrap().to_string()).collect()
}

#[test]
fn the_usage_lists_every_command() {
    let unlisted: Vec<String> = dispatched_commands()
        .into_iter()
        .filter(|command| !USAGE.contains(&format!("harmo {command}")))
        .collect();
    assert_eq!(unlisted, Vec::<String>::new());
}
