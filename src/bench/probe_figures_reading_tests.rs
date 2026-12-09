use super::*;
use crate::pitch::tpc_from_name;
use crate::score::slicing::SliceNote;

const ENTRY: FigureVariant = FigureVariant { beat: BeatUnit::Metric, seventh: SeventhReading::FromEntry };

fn tpc(name: &str) -> Tpc {
    tpc_from_name(name).unwrap()
}

fn note(name: &str, midi: i32) -> SliceNote {
    SliceNote { tpc: tpc(name), midi, attacked: true, onset_level: 2, part: 0, melody: false }
}

/// One slice per quarter note of a bar of 4/4, each sounding the given notes.
fn slices(beats: &[Vec<SliceNote>]) -> Vec<Slice> {
    let slice = |(index, notes): (usize, &Vec<SliceNote>)| Slice {
        start: index as f64,
        duration: 1.0,
        notes: notes.clone(),
        measure: 0,
        metric_level: 2,
        phrase: 0,
        key_signature: None,
        replaces_ending: None,
    };
    beats.iter().enumerate().map(slice).collect()
}

fn bar() -> Vec<Measure> {
    vec![Measure { number: "1".into(), start: 0.0, duration: 4.0, beats: 4, beat_type: 4 }]
}

/// The first-ranked reading's label over the whole bar.
fn whole_bar(root: &str, quality: Quality, bass: &str) -> Vec<Option<Label>> {
    let key = Key::parse("C", "major").unwrap();
    let label = Label::new(key, None, Chord::new(tpc(root), quality), tpc(bass));
    vec![Some(label); 32]
}

/// Returns the figures read at the start of each beat.
fn figures(beats: &[Vec<SliceNote>], top: &[Option<Label>], variant: FigureVariant) -> Vec<String> {
    let read = read_figures(&slices(beats), &bar(), top, variant);
    (0..4).map(|beat| read[beat * 8].unwrap().figure()).collect()
}

#[test]
fn bass_moving_to_the_third_on_a_beat_gives_a_first_inversion_from_there() {
    let root = vec![note("C", 48), note("E", 64), note("G", 67)];
    let third = vec![note("E", 52), note("G", 67), note("C", 72)];
    let beats = [root.clone(), root, third.clone(), third];
    assert_eq!(figures(&beats, &whole_bar("C", Quality::Major, "C"), ENTRY), ["I", "I", "I6", "I6"]);
}

#[test]
fn seventh_counts_from_the_beat_it_enters() {
    let triad = vec![note("G", 43), note("B", 59), note("D", 62)];
    let seventh = vec![note("G", 43), note("B", 59), note("F", 65)];
    let beats = [triad.clone(), triad, seventh.clone(), triad_with_rest()];
    assert_eq!(
        figures(&beats, &whole_bar("G", Quality::DominantSeventh, "G"), ENTRY),
        ["V", "V", "V7", "V7"]
    );
}

fn triad_with_rest() -> Vec<SliceNote> {
    vec![note("G", 43), note("B", 59)]
}

#[test]
fn seventh_read_each_beat_leaves_a_beat_without_it() {
    let triad = vec![note("G", 43), note("B", 59), note("D", 62)];
    let seventh = vec![note("G", 43), note("B", 59), note("F", 65)];
    let beats = [triad.clone(), seventh, triad.clone(), triad];
    let variant = FigureVariant { seventh: SeventhReading::EachBeat, ..ENTRY };
    assert_eq!(figures(&beats, &whole_bar("G", Quality::Major, "G"), variant), ["V", "V7", "V", "V"]);
}

#[test]
fn beat_without_a_chord_tone_keeps_the_figure_before_it() {
    let third = vec![note("E", 52), note("G", 67), note("C", 72)];
    let foreign = vec![note("D", 50), note("F", 65)];
    let beats = [third.clone(), foreign.clone(), foreign.clone(), foreign];
    assert_eq!(figures(&beats, &whole_bar("C", Quality::Major, "C"), ENTRY), ["I6", "I6", "I6", "I6"]);
}
