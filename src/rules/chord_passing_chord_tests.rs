use super::*;
use crate::engine::bass::Bass;
use crate::engine::chord_hooks::ChordHistory;
use crate::engine::model::{ChordHypothesisId, Function, KeySegment};
use crate::engine::test_layers::{chord_segment, path_of};
use crate::pitch::tpc_from_name;
use crate::score::slicing::SliceNote;
use crate::theory::key::{Key, Mode};

/// A note named with its octave, such as `C3`, as (MIDI number, spelling).
fn pitch(name: &str) -> (i32, i32) {
    let (letter, octave) = name.split_at(name.len() - 1);
    let tpc = tpc_from_name(letter).unwrap();
    let semitone = (tpc * 7).rem_euclid(12);
    (12 * (octave.parse::<i32>().unwrap() + 1) + semitone, tpc)
}

/// Returns one slice per beat, each sounding the named notes, lowest first.
fn slices(beats: &[&[&str]]) -> Vec<Slice> {
    let note = |name: &&str| {
        let (midi, tpc) = pitch(name);
        SliceNote { tpc, midi, attacked: true, onset_level: 2, part: 0, melody: false }
    };
    let slice = |(i, names): (usize, &&[&str])| Slice {
        start: i as f64,
        duration: 1.0,
        notes: names.iter().map(note).collect(),
        measure: 0,
        metric_level: 2,
        phrase: 0,
        key_signature: None,
        replaces_ending: None,
    };
    beats.iter().enumerate().map(slice).collect()
}

/// A segment reading a chord over the given bass note, having heard the given members.
fn segment(chord: Chord, bass: &str, members_heard: u8) -> ChordSegment {
    let heard = chord_segment(chord);
    ChordSegment { members_heard, bass: Bass { note: Some(pitch(bass)), ..heard.bass }, ..heard }
}

fn triad(root: &str, quality: Quality) -> Chord {
    Chord::new(tpc_from_name(root).unwrap(), quality)
}

/// Scores the transition into a chord on the third beat, after the chords of the first two beats
/// heard as the given segments.
fn score(beats: &[&[&str]; 3], segments: [ChordSegment; 2], next: Chord) -> f32 {
    let slices = slices(beats);
    let key = Key::new(tpc_from_name("C").unwrap(), Mode::Major);
    let layers = path_of(&segments.map(|heard| KeySegment { heard, function: Function::diatonic(key) }));
    let middle = ChordSegment { start: 1, ..segments[1] };
    let context = ChordTransitionContext {
        previous: Some(&middle),
        next,
        slice: &slices[2],
        history: ChordHistory::new(&layers, &slices, ChordHypothesisId::new(1)),
    };
    passing_chord(&context, &[])
}

/// The segments of C major over the given bass and D minor over D without its fifth.
fn c_then_d_minor(c_bass: &str) -> [ChordSegment; 2] {
    [segment(triad("C", Quality::Major), c_bass, 0b111), segment(triad("D", Quality::Minor), "D3", 0b011)]
}

#[test]
fn ii_without_its_fifth_between_i_and_i6_costs() {
    let segments = c_then_d_minor("C3");
    let beats: [&[&str]; 3] = [&["C3", "G4", "C5", "E5"], &["D3", "F4"], &["E3", "G4", "C5"]];
    assert_eq!(score(&beats, segments, triad("C", Quality::Major)), -1.0);
}

#[test]
fn ii_whose_fifth_sounded_is_free() {
    let segments = c_then_d_minor("C3").map(|s| ChordSegment { members_heard: 0b111, ..s });
    let beats: [&[&str]; 3] = [&["C3", "G4", "C5", "E5"], &["D3", "F4", "A4"], &["E3", "G4", "C5"]];
    assert_eq!(score(&beats, segments, triad("C", Quality::Major)), 0.0);
}

#[test]
fn ii_over_a_bass_that_leaps_is_free() {
    let segments = c_then_d_minor("C3");
    let beats: [&[&str]; 3] = [&["C3", "G4", "C5", "E5"], &["D3", "F4"], &["E2", "G4", "C5"]];
    assert_eq!(score(&beats, segments, triad("C", Quality::Major)), 0.0);
}

#[test]
fn ii_between_two_root_positions_is_free() {
    let segments = c_then_d_minor("C3");
    let beats: [&[&str]; 3] = [&["C3", "G4", "C5", "E5"], &["D3", "F4"], &["C3", "G4", "E5"]];
    assert_eq!(score(&beats, segments, triad("C", Quality::Major)), 0.0);
}

#[test]
fn ii_without_its_fifth_between_i6_and_i_costs() {
    let segments = c_then_d_minor("E3");
    let beats: [&[&str]; 3] = [&["E3", "G4", "C5"], &["D3", "F4"], &["C3", "G4", "E5"]];
    assert_eq!(score(&beats, segments, triad("C", Quality::Major)), -1.0);
}
