//! Features of the music in a passage that departs to another key,
//! each of which a listener could know from what has sounded by some point in the passage.

use super::area_passages::{Departure, is_diatonic, is_tonic};
use super::piece_context::PieceContext;
use crate::bench::frames::{FRAME, label_runs};
use crate::pitch::pitch_class;
use crate::score::meter::metric_level;
use crate::score::slicing::measure_at;
use crate::theory::chord::Quality;
use crate::theory::key::{Degree, Key, Mode};
use crate::theory::label::Label;
use serde::Serialize;

/// The metric level from which a beat counts as strong: the downbeat or the middle of a duple bar.
const STRONG_BEAT: u8 = 3;

#[derive(Clone, Debug, Default, Serialize)]
pub struct Features {
    pub quarters: f64,
    pub chord_changes: u32,
    /// Distinct chords (root and quality) whose members all lie in the new key's scale.
    pub distinct_in_new: u32,
    /// Quarter notes from the passage's start to the first V(7)–I in the new key,
    /// both in root position, with I on a strong beat.
    pub authentic_cadence: Option<f64>,
    pub cadential_six_four: bool,
    pub fermata_on_tonic: bool,
    pub fermata_on_dominant: bool,
    /// Shares of the passage's frames on which the old tonic's pitch class sounds,
    /// a pitch class of the new key outside the old key's scale sounds,
    /// and, after the first such pitch class, a pitch class of the old key outside the new key's scale.
    pub old_tonic_share: f64,
    pub new_tone_share: f64,
    pub old_tone_after_new: Option<f64>,
    /// Share of the passage's frames on the new key's tonic triad, and how many times it arrives.
    pub tonic_share: f64,
    pub tonic_arrivals: u32,
    pub dominant: bool,
    pub predominant_before_dominant: bool,
    /// The chords heard in the new key from the passage's start, whatever the analyst's labels' keys.
    pub stretch: Stretch,
    /// The same, ended also by the old key's tonic triad.
    pub stretch_without_old_tonic: Stretch,
}

/// The run of chords from a passage's start whose members all lie in the new key's scale,
/// or that are its dominant, wherever the analyst's passage ends.
/// A listener knows it so far at every point while it lasts.
#[derive(Clone, Debug, Default, Serialize)]
pub struct Stretch {
    pub quarters: f64,
    pub chord_changes: u32,
    pub distinct: u32,
    pub tonic_arrivals: u32,
    pub authentic_cadence: bool,
}

pub fn features(context: &PieceContext, departure: &Departure) -> Features {
    let (start, end, to) = (departure.start, departure.end, departure.to);
    let main = context.main_frames();
    let chords: Vec<(usize, usize, Label)> = label_runs(main)
        .into_iter()
        .filter(|&(s, e)| e >= start && s < end)
        .filter_map(|(s, e)| Some((s, e, main[s]?)))
        .collect();
    let inside: Vec<_> = chords.iter().copied().filter(|c| c.1 > start).collect();
    let frames = (end - start) as f64;
    let tonic_frames: usize =
        inside.iter().filter(|c| is_tonic(&c.2, to)).map(|c| c.1 - c.0.max(start)).sum();
    let sounds = |pcs: u16| (start..end).filter(|&f| context.piece.sounds.sounding[f] & pcs != 0).count();
    let (new_tones, old_tones) =
        (scale_mask(to) & !scale_mask(departure.from), scale_mask(departure.from) & !scale_mask(to));
    Features {
        quarters: frames * FRAME,
        chord_changes: inside.len().saturating_sub(1) as u32,
        distinct_in_new: distinct_in(&inside, to),
        authentic_cadence: authentic_cadence(context, &inside, to)
            .map(|f| (f.max(start) - start) as f64 * FRAME),
        cadential_six_four: inside.windows(2).any(|w| is_six_four(&w[0].2, to) && is_dominant(&w[1].2, to)),
        fermata_on_tonic: inside.iter().any(|c| is_tonic(&c.2, to) && ends_phrase(context, c.1)),
        fermata_on_dominant: inside.iter().any(|c| is_dominant(&c.2, to) && ends_phrase(context, c.1)),
        old_tonic_share: sounds(1 << pitch_class(departure.from.tonic)) as f64 / frames,
        new_tone_share: sounds(new_tones) as f64 / frames,
        old_tone_after_new: old_after_new(context, (start, end), new_tones, old_tones),
        tonic_share: tonic_frames as f64 / frames,
        tonic_arrivals: inside.iter().filter(|c| is_tonic(&c.2, to)).count() as u32,
        dominant: inside.iter().any(|c| is_dominant(&c.2, to)),
        predominant_before_dominant: chords
            .windows(2)
            .any(|w| w[1].0 >= start && is_predominant(&w[0].2, to) && is_dominant(&w[1].2, to)),
        stretch: stretch(context, start, to, None),
        stretch_without_old_tonic: stretch(context, start, to, Some(departure.from)),
    }
}

fn stretch(context: &PieceContext, start: usize, key: Key, old: Option<Key>) -> Stretch {
    let main = context.main_frames();
    let is_old_tonic = |l: &Label| old.is_some_and(|old| is_tonic(l, old));
    let fits = |l: &Label| (is_dominant(l, key) || is_diatonic(l, key)) && !is_old_tonic(l);
    let mut chords: Vec<(usize, usize, Label)> = Vec::new();
    for (s, e) in label_runs(main).into_iter().filter(|&(_, e)| e > start) {
        let Some(label) = main[s] else { break };
        let same =
            chords.last().is_some_and(|c| c.2.chord() == label.chord() && c.2.inversion == label.inversion);
        match chords.last_mut() {
            Some(last) if same => last.1 = e,
            Some(_) if !fits(&label) => break,
            _ => chords.push((s.max(start), e, label)),
        }
    }
    Stretch {
        quarters: chords.last().map_or(0.0, |c| (c.1 - start) as f64 * FRAME),
        chord_changes: chords.len().saturating_sub(1) as u32,
        distinct: distinct_in(&chords, key),
        tonic_arrivals: chords.iter().filter(|c| is_tonic(&c.2, key)).count() as u32,
        authentic_cadence: authentic_cadence(context, &chords, key).is_some(),
    }
}

/// The pitch classes of the key's scale: major, or harmonic minor.
fn scale_mask(key: Key) -> u16 {
    let raised = |n: u8| key.mode == Mode::Minor && n == 7;
    let degree = |n: u8| Degree { number: n, alteration: raised(n) as i8 };
    (1..=7).fold(0, |mask, n| mask | 1 << pitch_class(key.tpc_of(degree(n))))
}

fn distinct_in(chords: &[(usize, usize, Label)], key: Key) -> u32 {
    let mut seen: Vec<_> =
        chords.iter().filter(|c| is_diatonic(&c.2, key)).map(|c| (c.2.root, c.2.quality)).collect();
    seen.sort_by_key(|&(root, quality)| (root, quality as u8));
    seen.dedup();
    seen.len() as u32
}

/// Returns the first frame of the tonic in the passage's first authentic cadence in `key`.
fn authentic_cadence(context: &PieceContext, chords: &[(usize, usize, Label)], key: Key) -> Option<usize> {
    let is_root_dominant =
        |l: &Label| l.inversion == 0 && matches!(l.quality, Quality::Major | Quality::DominantSeventh);
    chords
        .windows(2)
        .find(|w| {
            is_dominant(&w[0].2, key)
                && is_root_dominant(&w[0].2)
                && is_tonic(&w[1].2, key)
                && w[1].2.inversion == 0
                && level_at(context, w[1].0) >= STRONG_BEAT
        })
        .map(|w| w[1].0)
}

fn level_at(context: &PieceContext, frame: usize) -> u8 {
    let measures = &context.piece.measures;
    let time = frame as f64 * FRAME;
    measures.get(measure_at(measures, time)).map_or(0, |m| metric_level(m, time - m.start))
}

/// Reports whether a fermata ends the chord that ends before frame `end`.
fn ends_phrase(context: &PieceContext, end: usize) -> bool {
    let phrase = |frame: usize| context.piece.slices[context.frame_slices[frame]].phrase;
    end < context.frame_slices.len() && end > 0 && phrase(end) > phrase(end - 1)
}

/// Reports whether the label is V, V7 or a diminished chord on the leading tone of `key`.
fn is_dominant(label: &Label, key: Key) -> bool {
    let degree = key.degree_of(label.root);
    let is_fifth = degree == Degree { number: 5, alteration: 0 };
    let leading = Degree { number: 7, alteration: (key.mode == Mode::Minor) as i8 };
    let diminished = matches!(
        label.quality,
        Quality::Diminished | Quality::DiminishedSeventh | Quality::HalfDiminishedSeventh
    );
    (is_fifth && matches!(label.quality, Quality::Major | Quality::DominantSeventh))
        || (degree == leading && diminished)
}

/// Reports whether the label is ii, IV, the Neapolitan or an augmented sixth in `key`.
fn is_predominant(label: &Label, key: Key) -> bool {
    let degree = key.degree_of(label.root);
    let natural = |n: u8| degree == Degree { number: n, alteration: 0 };
    let augmented_sixth =
        matches!(label.quality, Quality::ItalianSixth | Quality::FrenchSixth | Quality::GermanSixth);
    let neapolitan = degree == Degree { number: 2, alteration: -1 } && label.quality == Quality::Major;
    (natural(2) || natural(4)) && label.quality != Quality::DominantSeventh || augmented_sixth || neapolitan
}

fn is_six_four(label: &Label, key: Key) -> bool {
    is_tonic(label, key) && label.inversion == 2
}

fn old_after_new(context: &PieceContext, (start, end): (usize, usize), new: u16, old: u16) -> Option<f64> {
    let sounding = &context.piece.sounds.sounding;
    let first = (start..end).find(|&f| sounding[f] & new != 0)?;
    let after = (first..end).filter(|&f| sounding[f] & old != 0).count();
    Some(after as f64 / (end - first) as f64)
}
