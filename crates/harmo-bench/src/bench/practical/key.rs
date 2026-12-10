//! The practical verdict on a label's key where no equivalence credits the label.

use crate::bench::equivalence::ExpertView;
use crate::bench::equivalence::detail::JudgedReading;
use crate::bench::practical::Category;
use harmo::pitch::pitch_class;
use harmo::theory::key::{Key, Mode};
use harmo::theory::label::Label;

/// How a label's key stands against the expert's, the defensible relations in the order they are tried.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum KeyVerdict {
    /// The expert's key, or one that the equivalences count as the expert's.
    Same,
    /// The expert holds the label's key within the reach:
    /// the two place a change of key at different chords.
    /// Kostka, Payne and Almén (2023, p. 304) call finding the point of modulation
    /// "open to differing interpretations".
    Placement,
    /// Within the reach, the expert applies a chord to the tonic of the label's key,
    /// or the reading applies one to the tonic of the expert's key:
    /// one tonicizes where the other modulates (Kostka, Payne and Almén 2023, pp. 298, 312).
    Tonicization,
    /// The expert's tonic in the other mode. Kostka, Payne and Almén (2023, p. 298)
    /// do not count a change of mode as a change of key.
    Parallel,
    /// The relative key of the expert's, which has the same key signature and so the same chords.
    /// Kostka, Payne and Almén (2023, p. 105) note that minor-mode music has "a decided tendency
    /// to drift" toward its relative major.
    Relative,
    /// The expert's key spelled another way, such as B major for C-flat major. Kostka, Payne and
    /// Almén (2023, p. 300): "no modulation has occurred because the keynote is unchanged".
    Enharmonic,
    Unexplained,
}

/// Returns how the key of the reading's label at the frame stands against the expert's.
/// Both must give a label there. The reach is that of the pivot equivalence.
/// A relative or respelled key counts only where `related` allows it.
pub fn key_verdict(view: &ExpertView, reading: &JudgedReading, frame: usize, related: bool) -> KeyVerdict {
    let (Some(label), Some(truth)) = (reading.labels[frame], view.labels[frame]) else {
        return KeyVerdict::Unexplained;
    };
    let reach = view.judging.pivot_frames;
    if view.is_key_credited_in(reading, frame) {
        KeyVerdict::Same
    } else if near(view.labels, frame, reach).any(|l| l.key == label.key) {
        KeyVerdict::Placement
    } else if is_tonicized_near(view.labels, label.key, (frame, reach))
        || is_tonicized_near(reading.labels, truth.key, (frame, reach))
    {
        KeyVerdict::Tonicization
    } else if label.key.tonic == truth.key.tonic {
        KeyVerdict::Parallel
    } else if related && is_relative(label.key, truth.key) {
        KeyVerdict::Relative
    } else if related && is_respelled(label.key, truth.key) {
        KeyVerdict::Enharmonic
    } else {
        KeyVerdict::Unexplained
    }
}

/// Returns the category of the key alone of the reading's label at the frame, or `None` where the expert
/// gives no label: right where it is the expert's key, written differently where the equivalences count it as the
/// expert's, defensible where it stands in one of the defensible relations whatever the chord, and
/// unexplained otherwise or where the reading gives no label.
pub fn key_category(
    view: &ExpertView,
    reading: &JudgedReading,
    frame: usize,
    related: bool,
) -> Option<Category> {
    let truth = view.labels.get(frame).copied().flatten()?;
    let Some(label) = reading.labels[frame] else {
        return Some(Category::Unexplained);
    };
    if label.key == truth.key {
        return Some(Category::Right);
    }
    Some(match key_verdict(view, reading, frame, related) {
        KeyVerdict::Same => Category::Rewritten,
        KeyVerdict::Unexplained => Category::Unexplained,
        _ => Category::Defensible,
    })
}

/// Reports whether one key is the relative major or minor of the other.
/// The minor tonic lies three fifths above the major tonic.
fn is_relative(a: Key, b: Key) -> bool {
    let is_minor_of = |minor: Key, major: Key| {
        minor.mode == Mode::Minor && major.mode == Mode::Major && minor.tonic == major.tonic + 3
    };
    is_minor_of(a, b) || is_minor_of(b, a)
}

/// Reports whether the two keys sound the same and are spelled differently.
fn is_respelled(a: Key, b: Key) -> bool {
    a.mode == b.mode && a.tonic != b.tonic && pitch_class(a.tonic) == pitch_class(b.tonic)
}

/// Reports whether some label within the reach of the frame, read in another key,
/// applies its chord to the tonic of `key`.
fn is_tonicized_near(labels: &[Option<Label>], key: Key, (frame, reach): (usize, usize)) -> bool {
    near(labels, frame, reach).any(|l| l.key != key && l.tonicized.is_some_and(|t| t.tonic == key.tonic))
}

/// Returns the labels within `reach` frames of the frame, on either side.
fn near(labels: &[Option<Label>], frame: usize, reach: usize) -> impl Iterator<Item = &Label> {
    let end = (frame + reach + 1).min(labels.len());
    labels[frame.saturating_sub(reach)..end].iter().flatten()
}

#[cfg(test)]
#[path = "key_tests.rs"]
mod tests;
