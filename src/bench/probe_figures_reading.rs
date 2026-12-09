//! Round 30 probe: re-reads the figure (the chord member in the bass, and whether the seventh sounds)
//! beat by beat inside each harmony of the reading ranked first at the end, keeping its key, root and triad.
//! A harmony is a run of frames with one key, one applied key, one root and one triad.
//! Each beat's figure uses only the music heard by the beat and at most two quarter notes after it.

use super::frames::FRAME;
use crate::pitch::{Tpc, pitch_class};
use crate::score::meter::beat_length;
use crate::score::model::{Measure, Offset};
use crate::score::slicing::Slice;
use crate::theory::chord::{Chord, Quality};
use crate::theory::key::Key;
use crate::theory::label::Label;

/// How far past a beat's onset its figure may look, in quarter notes.
const LOOKAHEAD: Offset = 2.0;
const EPSILON: f64 = 1e-6;

/// The unit in which the figure is re-read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BeatUnit {
    /// The beat of the time signature: a quarter in 4/4, a dotted quarter in 6/8, a half in 2/2.
    Metric,
    Quarter,
}

/// When a seventh counts as sounding.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SeventhReading {
    /// Only a harmony that the reading ranked first at the end reads as a seventh chord somewhere has a seventh, from the beat in which it first sounds.
    FromEntry,
    /// Any harmony has a seventh in each beat in which one sounds, and not in the others.
    EachBeat,
}

#[derive(Clone, Copy, Debug)]
pub struct FigureVariant {
    pub beat: BeatUnit,
    pub seventh: SeventhReading,
}

/// Returns the reading ranked first at the end with each harmony's figure re-read beat by beat.
pub fn read_figures(
    slices: &[Slice],
    measures: &[Measure],
    top: &[Option<Label>],
    variant: FigureVariant,
) -> Vec<Option<Label>> {
    let beats = beat_times(measures, variant.beat);
    let mut read = top.to_vec();
    for (start, end) in harmony_runs(top) {
        let span = HarmonySpan { slices, label: span_label(&top[start..end]), start: start as f64 * FRAME };
        let windows = windows(&beats, span.start, end as f64 * FRAME);
        let mut bass = top[start].unwrap().bass();
        for window in windows.windows(2) {
            let figure = span.figure_at((window[0], window[1]), bass, variant.seventh);
            bass = figure.bass();
            frames_in(window[0], window[1]).for_each(|frame| read[frame] = Some(figure));
        }
    }
    read
}

/// Returns the label that stands for a harmony: its first seventh chord, if the reading ranked first at the end has one there,
/// or else its first label.
fn span_label(labels: &[Option<Label>]) -> Label {
    let is_seventh = |l: &&Label| l.quality.triad().is_some();
    labels.iter().flatten().find(is_seventh).or(labels[0].as_ref()).copied().unwrap()
}

/// Returns the key, applied key, root and triad that make a frame's harmony.
pub fn harmony_of(label: &Label) -> (Key, Option<Key>, Tpc, Quality) {
    (label.key, label.tonicized, label.root, triad_of(label.quality))
}

/// Returns the triad a seventh chord is built on, or the quality itself.
pub fn triad_of(quality: Quality) -> Quality {
    quality.triad().unwrap_or(quality)
}

/// Splits the labelled frames into runs of one harmony, as (first frame, one past the last).
fn harmony_runs(top: &[Option<Label>]) -> Vec<(usize, usize)> {
    let same = |a: &Option<Label>, b: &Option<Label>| match (a, b) {
        (Some(a), Some(b)) => harmony_of(a) == harmony_of(b),
        _ => false,
    };
    let mut runs = Vec::new();
    let mut start = 0;
    for frame in 1..=top.len() {
        if frame == top.len() || !same(&top[frame], &top[start]) {
            if top[start].is_some() {
                runs.push((start, frame));
            }
            start = frame;
        }
    }
    runs
}

/// Returns the onsets of every beat of the score, in order.
fn beat_times(measures: &[Measure], unit: BeatUnit) -> Vec<Offset> {
    let mut times = Vec::new();
    for measure in measures {
        let beat = if unit == BeatUnit::Metric { beat_length(measure) } else { 1.0 };
        let shortfall = (measure.nominal_duration() - measure.duration).max(0.0);
        let mut time = measure.start + (beat - shortfall.rem_euclid(beat)).rem_euclid(beat);
        while time < measure.start + measure.duration - EPSILON {
            times.push(time);
            time += beat;
        }
    }
    times
}

/// Returns the boundaries of the beats within a span, starting with the span's start.
fn windows(beats: &[Offset], start: Offset, end: Offset) -> Vec<Offset> {
    let inside = beats.iter().copied().filter(|&t| t > start + EPSILON && t < end - EPSILON);
    std::iter::once(start).chain(inside).chain([end]).collect()
}

fn frames_in(start: Offset, end: Offset) -> std::ops::Range<usize> {
    let first = (start / FRAME - EPSILON).ceil() as usize;
    let last = (end / FRAME - EPSILON).ceil() as usize;
    first..last
}

/// Returns the figure of a harmony heard between two times, with the seventh read in that span alone:
/// the lowest chord tone sounding at the onset, or else the first struck before the end,
/// and the label's own bass if none sounds.
pub fn figure_between(slices: &[Slice], label: Label, (onset, end): (Offset, Offset)) -> Label {
    let span = HarmonySpan { slices, label, start: onset };
    span.figure_at((onset, end), label.bass(), SeventhReading::EachBeat)
}

/// One harmony of the reading ranked first at the end, as its frames are re-read.
struct HarmonySpan<'a> {
    slices: &'a [Slice],
    label: Label,
    start: Offset,
}

impl HarmonySpan<'_> {
    /// Returns the figure heard in a beat, given the bass of the beat before it.
    fn figure_at(&self, (onset, end): (Offset, Offset), bass: Tpc, seventh: SeventhReading) -> Label {
        let horizon = end.min(onset + LOOKAHEAD);
        let heard_from = if seventh == SeventhReading::FromEntry { self.start } else { onset };
        let quality = self.quality_heard(heard_from, horizon, seventh);
        let chord = Chord::new(self.label.root, quality);
        let bass = self.bass_heard(chord, onset, horizon).unwrap_or(bass);
        Label::new(self.label.key, self.label.tonicized, chord, bass)
    }

    /// Returns the harmony's quality, with a seventh if one sounds between the two times.
    fn quality_heard(&self, from: Offset, until: Offset, reading: SeventhReading) -> Quality {
        let candidates = seventh_candidates(self.label.quality, reading);
        if candidates.is_empty() {
            return self.label.quality;
        }
        let sounds = |quality: &Quality| {
            let seventh = pitch_class(self.label.root + quality.template()[3]);
            self.sounding(from, until)
                .any(|slice| slice.notes.iter().any(|n| pitch_class_of(n.midi) == seventh))
        };
        candidates.into_iter().find(sounds).unwrap_or(triad_of(self.label.quality))
    }

    /// Returns the lowest chord tone sounding at the onset, or else the first struck before the horizon,
    /// spelled as the chord spells it.
    fn bass_heard(&self, chord: Chord, onset: Offset, horizon: Offset) -> Option<Tpc> {
        let member = |midi: i32| chord.members().find(|&m| pitch_class(m) == pitch_class_of(midi));
        let lowest = |slice: &Slice| slice.notes.iter().find_map(|n| member(n.midi));
        self.sounding(onset, horizon).find_map(lowest)
    }

    /// Returns the slices that sound between the two times, in order.
    fn sounding(&self, from: Offset, until: Offset) -> impl Iterator<Item = &Slice> {
        let first = self.slices.partition_point(|s| s.start <= from + EPSILON).saturating_sub(1);
        self.slices[first..].iter().take_while(move |s| s.start < until - EPSILON)
    }
}

/// Returns the seventh chords whose seventh would be heard over a harmony, the first-ranked reading's own first.
/// An empty list leaves the quality as it is.
fn seventh_candidates(quality: Quality, reading: SeventhReading) -> Vec<Quality> {
    let own = quality.triad().map(|_| quality);
    if reading == SeventhReading::FromEntry {
        return own.into_iter().collect();
    }
    let common = match triad_of(quality) {
        Quality::Major => vec![Quality::DominantSeventh, Quality::MajorSeventh],
        Quality::Minor => vec![Quality::MinorSeventh],
        Quality::Diminished => vec![Quality::HalfDiminishedSeventh, Quality::DiminishedSeventh],
        _ => vec![],
    };
    own.into_iter().chain(common.into_iter().filter(|&q| Some(q) != own)).collect()
}

fn pitch_class_of(midi: i32) -> u8 {
    midi.rem_euclid(12) as u8
}

#[cfg(test)]
#[path = "probe_figures_reading_tests.rs"]
mod tests;
