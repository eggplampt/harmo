use super::*;
use crate::engine::bass::Bass;
use crate::engine::model::{Category, ChordSegment, Function};
use crate::pitch::{Tpc, tpc_from_name};
use crate::score::slicing::SliceNote;
use crate::theory::chord::{Chord, Quality};
use crate::theory::key::Mode;

fn tpc(name: &str) -> Tpc {
    tpc_from_name(name).unwrap()
}

fn c_major() -> Key {
    Key::new(tpc("C"), Mode::Major)
}

/// A segment of C major that opens on slice `start` with the chord on `root` over `bass`.
fn segment(start: u32, root: &str, quality: Quality, bass: &str) -> KeySegment {
    let bass = Bass { note: Some((36, tpc(bass))), ..Bass::default() };
    let heard = ChordSegment {
        chord: Chord::new(tpc(root), quality),
        start,
        duration: 1.0,
        members_heard: 0,
        bass,
        held_bass: None,
    };
    KeySegment { heard, function: Function::diatonic(c_major()) }
}

/// A segment of C major heard as an applied chord of the submediant, A minor.
fn applied_to_vi(start: u32, root: &str, quality: Quality, bass: &str) -> KeySegment {
    let a_minor = Key::new(tpc("A"), Mode::Minor);
    let function = Function { key: c_major(), tonicized: Some(a_minor), category: Category::Applied };
    KeySegment { function, ..segment(start, root, quality, bass) }
}

/// One slice per segment, at the given metric levels, whose highest note is `soprano` over a lower note.
fn slices(levels: &[u8], soprano: &str) -> Vec<Slice> {
    let note = |name: &str, midi: i32, level: u8| SliceNote {
        tpc: tpc(name),
        midi,
        attacked: true,
        part: 0,
        onset_level: level,
    };
    let slice = |(index, level): (usize, &u8)| Slice {
        start: index as f64,
        duration: 1.0,
        notes: vec![note("C", 48, *level), note(soprano, 72, *level)],
        measure: 0,
        metric_level: *level,
        phrase: 0,
        key_signature: None,
    };
    levels.iter().enumerate().map(slice).collect()
}

/// The type of cadence detected on the last segment.
fn detect_last(segments: &[KeySegment], levels: &[u8]) -> Option<CadenceKind> {
    let slices = slices(levels, "C");
    let index = segments.len() - 1;
    detect(&Moment { segments, index, slices: &slices, heard_until: f64::INFINITY, endings: &[] })
        .map(|judgment| judgment.kind)
}

fn ii6() -> KeySegment {
    segment(0, "D", Quality::Minor, "F")
}

fn cadential_six_four(start: u32) -> KeySegment {
    segment(start, "C", Quality::Major, "G")
}

#[test]
fn a_dominant_of_the_submediant_over_the_raised_fifth_after_the_dominant_leads_to_a_deceptive_cadence() {
    let segments = [
        ii6(),
        segment(1, "G", Quality::DominantSeventh, "G"),
        applied_to_vi(2, "E", Quality::DominantSeventh, "G#"),
        segment(3, "A", Quality::Minor, "A"),
    ];
    assert_eq!(detect_last(&segments, &[2, 4, 2, 4]), Some(CadenceKind::Deceptive));
}

#[test]
fn a_diminished_seventh_of_the_submediant_after_the_six_four_leads_to_a_deceptive_cadence() {
    let segments = [
        ii6(),
        cadential_six_four(1),
        applied_to_vi(2, "G#", Quality::DiminishedSeventh, "G#"),
        segment(3, "A", Quality::Minor, "A"),
    ];
    assert_eq!(detect_last(&segments, &[2, 4, 2, 4]), Some(CadenceKind::Deceptive));
}

#[test]
fn a_dominant_of_the_submediant_in_root_position_passes_through_no_raised_fifth() {
    let segments = [
        ii6(),
        segment(1, "G", Quality::DominantSeventh, "G"),
        applied_to_vi(2, "E", Quality::DominantSeventh, "E"),
        segment(3, "A", Quality::Minor, "A"),
    ];
    assert_eq!(detect_last(&segments, &[2, 4, 2, 4]), None);
}

#[test]
fn a_dominant_of_the_submediant_with_no_dominant_or_six_four_before_it_makes_no_cadence() {
    let segments = [
        ii6(),
        applied_to_vi(1, "G#", Quality::DiminishedSeventh, "G#"),
        segment(2, "A", Quality::Minor, "A"),
    ];
    assert_eq!(detect_last(&segments, &[2, 2, 4]), None);
}

#[test]
fn a_six_four_then_v42_then_the_tonic_in_first_inversion_is_an_evaded_cadence() {
    let segments = [
        ii6(),
        cadential_six_four(1),
        segment(2, "G", Quality::DominantSeventh, "F"),
        segment(3, "C", Quality::Major, "E"),
    ];
    assert_eq!(detect_last(&segments, &[2, 4, 2, 4]), Some(CadenceKind::Evaded));
}

#[test]
fn v42_to_the_tonic_in_first_inversion_without_a_six_four_makes_no_cadence() {
    let segments = [
        ii6(),
        segment(1, "G", Quality::DominantSeventh, "G"),
        segment(2, "G", Quality::DominantSeventh, "F"),
        segment(3, "C", Quality::Major, "E"),
    ];
    assert_eq!(detect_last(&segments, &[2, 4, 2, 4]), None);
}
