//! Tracks which rule files still compute what they need from earlier music for themselves.

use std::collections::BTreeSet;
use std::path::Path;

/// The rule files that still compute from earlier music for themselves rather than reading the memory
/// (see docs/design/listener-memory.md).
/// A file leaves the list when its rules move to the memory.
const STILL_COMPUTING: &[&str] = &[
    "chord_implied_harmony.rs",
    "chord_passing_chord.rs",
    "chord_rhythm.rs",
    "function_progression.rs",
    "key_cadence.rs",
    "key_held_dominant.rs",
    "key_modulation.rs",
    "key_nested_return.rs",
    "key_opening_tonic.rs",
    "key_pivot.rs",
    "key_raised_fourth.rs",
    "key_signature.rs",
    "key_six_four_tonicization.rs",
];

/// Code that reads earlier music:
/// the layer's earlier segments, the segment before a transition,
/// and the score's slices before the current one.
/// The slice before and the slices after the current one belong to the moment itself and are not listed.
const EARLIER_MUSIC: &[&str] = &["history.segments()", ".earlier()", "context.previous", "slices[.."];

/// A walk back through the slices that stops at the start of the current bar,
/// which reads the moment itself rather than earlier music.
const WITHIN_THE_BAR: &str = ".rev().take_while(together)";

#[test]
fn the_rules_still_computing_from_earlier_music_are_listed() {
    let detected = files_reading_earlier_music();
    let listed: BTreeSet<String> = STILL_COMPUTING.iter().map(|name| name.to_string()).collect();
    let added: Vec<_> = detected.difference(&listed).collect();
    let missing: Vec<_> = listed.difference(&detected).collect();
    assert!(
        added.is_empty() && missing.is_empty(),
        "read earlier music but are not listed: {added:?}; listed but no longer read it: {missing:?}"
    );
}

/// Returns the names of the rule files whose code, outside their tests, reads earlier music.
fn files_reading_earlier_music() -> BTreeSet<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/rules");
    let mut names = BTreeSet::new();
    for entry in std::fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if !name.ends_with("_tests.rs") && reads_earlier_music(&std::fs::read_to_string(&path).unwrap()) {
            names.insert(name);
        }
    }
    names
}

fn reads_earlier_music(source: &str) -> bool {
    let code = source.split("#[cfg(test)]").next().unwrap_or("");
    code.lines()
        .filter(|line| !line.trim_start().starts_with("//") && !line.contains(WITHIN_THE_BAR))
        .any(|line| EARLIER_MUSIC.iter().any(|pattern| mentions(line, pattern)))
}

/// Reports whether the line holds the pattern, not merely as the start of a longer name,
/// so that `context.previous` does not match `context.previous_slice`.
fn mentions(line: &str, pattern: &str) -> bool {
    let is_name_char = |c: char| c.is_alphanumeric() || c == '_';
    line.match_indices(pattern).any(|(at, _)| {
        let ends_in_name = pattern.ends_with(is_name_char);
        !ends_in_name || !line[at + pattern.len()..].starts_with(is_name_char)
    })
}
