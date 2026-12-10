//! The measure layout and title of a score, which the viewer uses to name places ("m. 14, beat 3"),
//! and its notes and tempos, which the viewer uses to play it.

use super::tempo::Tempo;
use harmo::score::meter::beat_length;
use harmo::score::model::{Measure, Offset, Score};
use roxmltree::{Document, ParsingOptions};
use serde::Serialize;

const EPSILON: f64 = 1e-6;

#[derive(Serialize, Debug, PartialEq)]
pub struct ScoreOutline {
    pub title: String,
    pub measures: Vec<OutlineMeasure>,
    /// Each sounding note's onset and duration, in quarter notes from the start of the piece,
    /// and its MIDI pitch, in order of onset and then of pitch.
    pub notes: Vec<(Offset, Offset, i32)>,
    /// The tempos the score gives, in time order. Empty when it gives none.
    pub tempos: Vec<Tempo>,
}

#[derive(Serialize, Debug, PartialEq)]
pub struct OutlineMeasure {
    /// The measure number as written in the score.
    pub number: String,
    pub start: Offset,
    pub duration: Offset,
    /// The length of a beat in quarter notes.
    pub beat_length: Offset,
    /// The beat on which the measure starts: 1, or later for a pickup measure.
    pub first_beat: f64,
}

pub fn outline(score: &Score, title: String, tempos: Vec<Tempo>) -> ScoreOutline {
    let measures = score.measures.iter().enumerate().map(|(i, m)| outline_measure(&score.measures, i, m));
    ScoreOutline { title, measures: measures.collect(), notes: outline_notes(score), tempos }
}

fn outline_notes(score: &Score) -> Vec<(Offset, Offset, i32)> {
    let mut notes: Vec<_> = score.notes.iter().map(|note| (note.onset, note.duration, note.midi)).collect();
    notes.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.2.cmp(&b.2)));
    notes
}

fn outline_measure(measures: &[Measure], index: usize, measure: &Measure) -> OutlineMeasure {
    let beat_length = beat_length(measure);
    let first_beat = if is_pickup(measures, index) { 1.0 + shortfall(measure) / beat_length } else { 1.0 };
    OutlineMeasure {
        number: measure.number.clone(),
        start: measure.start,
        duration: measure.duration,
        beat_length,
        first_beat,
    }
}

/// How far a measure falls short of the length its time signature gives.
fn shortfall(measure: &Measure) -> Offset {
    (measure.nominal_duration() - measure.duration).max(0.0)
}

/// Reports whether a short measure lacks its beginning: the first measure of the piece,
/// or one that completes the short measure before it, as after a repeat sign within a bar.
fn is_pickup(measures: &[Measure], index: usize) -> bool {
    let measure = &measures[index];
    if shortfall(measure) < EPSILON {
        return false;
    }
    match index.checked_sub(1).map(|previous| &measures[previous]) {
        None => true,
        Some(previous) => (shortfall(previous) - measure.duration).abs() < EPSILON,
    }
}

/// Returns the title that a MusicXML file gives its score: the composer, the work and the movement,
/// as far as the file names them.
pub fn title_of(musicxml: &str) -> Option<String> {
    let options = ParsingOptions { allow_dtd: true, ..ParsingOptions::default() };
    let document = Document::parse_with_options(musicxml, options).ok()?;
    let text_of = |tag: &str| -> Option<String> {
        let node = document.descendants().find(|n| n.has_tag_name(tag) && is_named(n.text()))?;
        Some(node.text()?.trim().trim_end_matches(':').to_string())
    };
    let composer = document
        .descendants()
        .find(|n| n.has_tag_name("creator") && n.attribute("type") == Some("composer") && is_named(n.text()))
        .and_then(|n| n.text().map(|t| t.trim().to_string()));
    let mut parts: Vec<String> =
        [composer, text_of("work-title"), text_of("movement-title")].into_iter().flatten().collect();
    parts.dedup();
    if parts.is_empty() { None } else { Some(parts.join(", ")) }
}

fn is_named(text: Option<&str>) -> bool {
    text.is_some_and(|t| !t.trim().is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use harmo::score::model::Note;

    fn measure(number: &str, start: Offset, duration: Offset) -> Measure {
        Measure { number: number.into(), start, duration, beats: 3, beat_type: 4 }
    }

    fn first_beats(measures: Vec<Measure>) -> Vec<f64> {
        let score = Score { measures, ..Score::default() };
        outline(&score, String::new(), vec![]).measures.iter().map(|m| m.first_beat).collect()
    }

    fn note(onset: Offset, duration: Offset, midi: i32) -> Note {
        Note {
            onset,
            duration,
            tpc: 0,
            midi,
            part: 0,
            voice: 1,
            tied_from_previous: false,
            has_fermata: false,
        }
    }

    #[test]
    fn notes_are_in_order_of_onset_and_then_of_pitch() {
        let notes = vec![note(1.0, 1.0, 60), note(0.0, 2.0, 67), note(0.0, 0.5, 48)];
        let score = Score { notes, ..Score::default() };
        let outlined = outline(&score, String::new(), vec![]).notes;
        assert_eq!(outlined, [(0.0, 0.5, 48), (0.0, 2.0, 67), (1.0, 1.0, 60)]);
    }

    #[test]
    fn an_opening_pickup_starts_on_the_beat_it_sounds() {
        assert_eq!(first_beats(vec![measure("0", 0.0, 1.0), measure("1", 1.0, 3.0)]), [3.0, 1.0]);
    }

    #[test]
    fn a_bar_cut_short_by_a_repeat_starts_on_its_first_beat_and_the_pickup_after_it_completes_it() {
        let measures = vec![measure("7", 0.0, 3.0), measure("8", 3.0, 2.0), measure("9", 5.0, 1.0)];
        assert_eq!(first_beats(measures), [1.0, 1.0, 3.0]);
    }

    #[test]
    fn the_title_joins_composer_work_and_movement_once_each() {
        let xml = "<score-partwise><work><work-title>Chorale 1:</work-title></work>\
            <movement-title>Chorale 1:</movement-title><identification>\
            <creator type=\"composer\">J. S. Bach</creator></identification></score-partwise>";
        assert_eq!(title_of(xml).as_deref(), Some("J. S. Bach, Chorale 1"));
    }
}
