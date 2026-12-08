//! Writes one item of the review sheet: the notes around a span and the analysis offered for them,
//! with the reading to judge marked.

use super::candidates::{Candidate, frame_time};
use crate::bench::frames::label_runs;
use crate::bench::runner::BenchPiece;
use crate::diagnose::piece_errors::describe;
use crate::pitch::{alteration, tpc_name};
use crate::score::slicing::{SliceNote, measure_at};

/// How much music is shown before and after the span, in quarter notes.
const CONTEXT: f64 = 4.0;

/// The instructions that head the sheet.
pub const INSTRUCTIONS: &str = "Each item below gives an excerpt of a score and one analysis of it. The excerpt is a list of moments: where each begins (the measure, then the quarter notes elapsed since its barline), how long it lasts in quarter notes, and the notes sounding, lowest first; `~` marks a note held from before. The analysis gives a key and a Roman numeral from each point where they change. One reading is marked `>>`, and the rest is its context.

For each item, decide whether a competent teacher of harmony would accept the marked reading, both its key and its Roman numeral with its inversion, as a defensible analysis of the music at that point. It need not be the reading you would choose. Accept it if a competent analyst could reasonably hold it: a tonicization read as a brief change of key or the reverse, another tenable chord where the notes allow two, a passing chord labelled or left unlabelled. Reject it if it misstates the harmony: a chord or root that the notes and their motion contradict, an inversion that the bass contradicts, a key that the context does not support, or a label that belongs to a neighbouring moment. Work out the harmony from the notes before deciding. The items come from several sources in random order; some are right and some are wrong.

Answer with a JSON array of one object per item: {\"id\": 1, \"verdict\": \"accept\"} or {\"id\": 1, \"verdict\": \"reject\"}.
";

/// Renders the excerpt and analysis of a candidate, without its source.
pub fn render_item(piece: &BenchPiece, candidate: &Candidate) -> String {
    let (start, end) = (frame_time(candidate.start), frame_time(candidate.end));
    let window = ((start - CONTEXT).max(0.0), end + CONTEXT);
    format!(
        "Excerpt from {} to {}.\nNotes:\n{}Analysis:\n{}",
        position(piece, window.0),
        position(piece, window.1.min(frame_time(candidate.shown.len()))),
        notes(piece, window),
        analysis(piece, candidate, window),
    )
}

/// Names a time as its measure and the quarter notes elapsed since the barline.
pub fn position(piece: &BenchPiece, time: f64) -> String {
    let Some(measure) = piece.measures.get(measure_at(&piece.measures, time)) else {
        return format!("{time}");
    };
    format!("m{} +{}", measure.number, rounded(time - measure.start))
}

/// Rounds a time to a thousandth of a quarter note, which hides the rounding of tuplets.
fn rounded(quarters: f64) -> f64 {
    (quarters * 1000.0).round() / 1000.0
}

fn notes(piece: &BenchPiece, (from, to): (f64, f64)) -> String {
    let sounding = piece.slices.iter().filter(|s| s.start + s.duration > from + 1e-6 && s.start < to - 1e-6);
    sounding
        .map(|slice| {
            let names: Vec<String> = slice.notes.iter().map(note_name).collect();
            let names = if names.is_empty() { "(rest)".to_string() } else { names.join(" ") };
            format!("  {:<12} lasting {}: {names}\n", position(piece, slice.start), rounded(slice.duration))
        })
        .collect()
}

/// Names a note with its octave, middle C being C4, and `~` when it is held from before.
fn note_name(note: &SliceNote) -> String {
    let natural = note.midi - alteration(note.tpc);
    let held = if note.attacked { "" } else { "~" };
    format!("{}{}{held}", tpc_name(note.tpc), natural.div_euclid(12) - 1)
}

fn analysis(piece: &BenchPiece, candidate: &Candidate, (from, to): (f64, f64)) -> String {
    let shown = |&(start, end, _): &(usize, usize, bool)| {
        frame_time(end) > from + 1e-6 && frame_time(start) < to - 1e-6
    };
    let line = |(start, _, judged): (usize, usize, bool)| {
        let begins = position(piece, frame_time(start));
        let label = describe(candidate.shown[start].as_ref());
        format!("  {} from {begins:<12} {label}\n", if judged { ">>" } else { "  " })
    };
    marked_runs(candidate).into_iter().filter(shown).map(line).collect()
}

/// Returns the runs of equal labels of the analysis shown, cut where the judged span begins and ends,
/// each with whether it lies in that span.
fn marked_runs(candidate: &Candidate) -> Vec<(usize, usize, bool)> {
    let mut runs = Vec::new();
    for (start, end) in label_runs(&candidate.shown) {
        let cuts = [candidate.start, candidate.end].into_iter().filter(|&cut| start < cut && cut < end);
        let bounds: Vec<usize> = std::iter::once(start).chain(cuts).chain([end]).collect();
        for pair in bounds.windows(2) {
            runs.push((pair[0], pair[1], pair[0] >= candidate.start && pair[1] <= candidate.end));
        }
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::candidates::Source;

    fn note(midi: i32, tpc: i32, attacked: bool) -> SliceNote {
        SliceNote { tpc, midi, attacked, part: 0, melody: false, onset_level: 0 }
    }

    #[test]
    fn a_span_inside_a_longer_label_is_marked_on_its_own() {
        let label = crate::theory::label::Label::new(
            crate::theory::key::Key::parse("C", "major").unwrap(),
            None,
            crate::theory::chord::Chord::new(0, crate::theory::chord::Quality::Major),
            0,
        );
        let candidate = Candidate { source: Source::Engine, start: 8, end: 16, shown: vec![Some(label); 24] };
        assert_eq!(marked_runs(&candidate), vec![(0, 8, false), (8, 16, true), (16, 24, false)]);
    }

    #[test]
    fn middle_c_is_in_the_fourth_octave() {
        assert_eq!(note_name(&note(60, 0, true)), "C4");
    }

    #[test]
    fn a_flat_keeps_the_octave_of_its_letter() {
        assert_eq!(note_name(&note(59, -7, true)), "Cb4");
    }

    #[test]
    fn a_held_note_is_marked() {
        assert_eq!(note_name(&note(66, 6, false)), "F#4~");
    }
}
