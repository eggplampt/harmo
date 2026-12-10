//! The practical verdict on a label's key where no equivalence credits the label.

use super::equivalence::ExpertView;
use super::equivalence_detail::JudgedReading;
use super::practical::Category;
use crate::pitch::pitch_class;
use crate::theory::key::{Key, Mode};
use crate::theory::label::Label;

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

/// What a key is judged as.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Judged {
    /// The key of a whole reading.
    Whole,
    /// A key alone, offered with a reading of the moment's chord in it.
    Alone,
    /// A key alone, offered with no reading of the moment's chord in it, such as a key offered by layer that no
    /// hypothesis offered holds.
    Bare,
}

/// Returns how the key of the reading's label at the frame stands against the expert's, for a whole reading.
/// Both must give a label there. The reach is that of the pivot equivalence.
/// A relative or respelled key counts only where `related` allows it.
pub fn key_verdict(view: &ExpertView, reading: &JudgedReading, frame: usize, related: bool) -> KeyVerdict {
    key_relation(view, reading, frame, (related, Judged::Whole))
}

/// Returns how the key of the reading's label at the frame stands against the expert's, judged as `judged` says.
/// A key judged alone is held whatever the chord, so it is defensible in fewer ways than a whole reading: the other
/// mode counts only as the parallel minor of the expert's major key, since mixture borrows from the parallel minor
/// into a major key (Kostka, Payne and Almén 2023, p. 357) and a passage stays mainly in its own mode (p. 381).
/// A key offered with no reading of the moment's chord in it counts as a change of key placed at another chord, or as
/// a tonicization, only from the labels up to the moment.
pub fn key_relation(
    view: &ExpertView,
    reading: &JudgedReading,
    frame: usize,
    (related, judged): (bool, Judged),
) -> KeyVerdict {
    let (Some(label), Some(truth)) = (reading.labels[frame], view.labels[frame]) else {
        return KeyVerdict::Unexplained;
    };
    let reach = view.judging.pivot_frames;
    let after = if judged == Judged::Bare { 0 } else { reach };
    let span = (frame, reach, after);
    if view.is_key_credited_in(reading, frame) {
        KeyVerdict::Same
    } else if near(view.labels, span).any(|l| l.key == label.key) {
        KeyVerdict::Placement
    } else if is_tonicized_near(view.labels, label.key, span)
        || is_tonicized_near(reading.labels, truth.key, span)
    {
        KeyVerdict::Tonicization
    } else if is_other_mode(label.key, truth.key, judged) {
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
/// expert's, defensible where it stands in one of the relations that `key_relation` admits for the key as `judged`,
/// and unexplained otherwise or where the reading gives no label.
pub fn key_category(
    view: &ExpertView,
    reading: &JudgedReading,
    frame: usize,
    judging: (bool, Judged),
) -> Option<Category> {
    let truth = view.labels.get(frame).copied().flatten()?;
    let Some(label) = reading.labels[frame] else {
        return Some(Category::Unexplained);
    };
    if label.key == truth.key {
        return Some(Category::Right);
    }
    Some(match key_relation(view, reading, frame, judging) {
        KeyVerdict::Same => Category::Rewritten,
        KeyVerdict::Unexplained => Category::Unexplained,
        _ => Category::Defensible,
    })
}

/// Reports whether `label` is the expert's tonic in the other mode, as `judged` admits:
/// for a key judged alone, only the parallel minor of a major key.
fn is_other_mode(label: Key, expert: Key, judged: Judged) -> bool {
    let is_borrowed = label.mode == Mode::Minor && expert.mode == Mode::Major;
    label.tonic == expert.tonic && (judged == Judged::Whole || is_borrowed)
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

/// Reports whether some label within the span, read in another key, applies its chord to the tonic of `key`.
fn is_tonicized_near(labels: &[Option<Label>], key: Key, span: (usize, usize, usize)) -> bool {
    near(labels, span).any(|l| l.key != key && l.tonicized.is_some_and(|t| t.tonic == key.tonic))
}

/// Returns the labels from `before` frames before the frame to `after` frames after it.
fn near(
    labels: &[Option<Label>],
    (frame, before, after): (usize, usize, usize),
) -> impl Iterator<Item = &Label> {
    let end = (frame + after + 1).min(labels.len());
    labels[frame.saturating_sub(before)..end].iter().flatten()
}

#[cfg(test)]
#[path = "practical_key_tests.rs"]
mod tests;
