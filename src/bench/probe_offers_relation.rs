//! How an offered reading relates to the first reading offered beside it, and where in the search it was held.

use crate::engine::history::segment_at;
use crate::engine::model::{ChordSegment, KeyHypothesisId};
use crate::engine::search::Analysis;
use crate::pitch::pitch_class;
use crate::theory::key::{Key, Mode};
use crate::theory::label::Label;

/// Where a hypothesis holding an offered reading was kept: in the beam, or beside it at another level
/// of detail, named by the kind of segment its line opened after, as far as the stored hypotheses tell.
pub fn source_of(analysis: &Analysis, hypothesis: KeyHypothesisId) -> &'static str {
    if !is_detail(analysis, hypothesis) {
        return "beam";
    }
    let store = &analysis.layers.key;
    let mut opening = hypothesis;
    while store.get(opening).parent != KeyHypothesisId::NONE && is_detail(analysis, store.get(opening).parent)
    {
        opening = store.get(opening).parent;
    }
    let exit = store.get(opening).parent;
    if exit == KeyHypothesisId::NONE {
        return "detail: unknown";
    }
    let Some(best) = store.ranking(slice_of(analysis, exit)).and_then(|beam| beam.first()) else {
        return "detail: unknown";
    };
    detail_kind(analysis, exit, best)
}

/// Names the rival after which a hypothesis at another level of detail opened, from the exit it opened after
/// and the beam's best hypothesis at the same slice.
fn detail_kind(analysis: &Analysis, exit: KeyHypothesisId, best: KeyHypothesisId) -> &'static str {
    let (rival, lead) = (analysis.layers.segment(exit), analysis.layers.segment(best));
    let (heard, held) = (rival.heard, lead.heard);
    if rival.function.key != lead.function.key {
        "detail: parent in another key"
    } else if heard.start > held.start {
        "detail: finer (a later change)"
    } else if heard.start < held.start {
        "detail: coarser (a chord held longer)"
    } else if heard.chord == held.chord {
        "detail: another bass"
    } else if heard.chord.root == held.chord.root && is_triad_and_seventh(&heard, &held) {
        "detail: with or without the seventh"
    } else {
        "detail: another chord"
    }
}

fn is_triad_and_seventh(a: &ChordSegment, b: &ChordSegment) -> bool {
    a.chord.quality.triad() == Some(b.chord.quality) || b.chord.quality.triad() == Some(a.chord.quality)
}

/// Returns the slice whose ranking stores the hypothesis.
fn slice_of(analysis: &Analysis, hypothesis: KeyHypothesisId) -> usize {
    analysis.layers.chord_hypothesis_of(hypothesis).reads as usize
}

fn is_detail(analysis: &Analysis, hypothesis: KeyHypothesisId) -> bool {
    let start = analysis.layers.key.detail_starts.get(slice_of(analysis, hypothesis)).copied();
    start.is_some_and(|start| hypothesis.0 >= start)
}

/// The first and last slices, plus one, of the segment that a hypothesis gives slice `at`.
/// A segment still open ends after the hypothesis's own slice.
pub fn span_at(analysis: &Analysis, hypothesis: KeyHypothesisId, at: usize) -> (usize, usize) {
    let layers = &analysis.layers;
    let mut end = slice_of(analysis, hypothesis) + 1;
    for last in layers.key.path_back(hypothesis) {
        let start = layers.segment(last).heard.start as usize;
        if start <= at {
            return (start, end);
        }
        end = start;
    }
    (at, end)
}

/// How the span of an alternative's segment stands against the first reading's.
pub fn span_relation(alternative: (usize, usize), first: (usize, usize)) -> &'static str {
    let inside = |a: (usize, usize), b: (usize, usize)| a.0 >= b.0 && a.1 <= b.1;
    if alternative == first {
        "same span"
    } else if inside(alternative, first) {
        "finer"
    } else if inside(first, alternative) {
        "coarser"
    } else {
        "shifted"
    }
}

/// Reports whether the first reading gives the alternative's label at some other slice of the alternative's span:
/// the alternative then hears a neighbouring chord of the first reading at another time.
pub fn is_neighbour(
    analysis: &Analysis,
    first: KeyHypothesisId,
    alternative: &Label,
    (start, end): (usize, usize),
) -> bool {
    (start..end).any(|slice| segment_at(analysis, first, slice).is_some_and(|s| s.label() == *alternative))
}

/// How the alternative's label differs from the first reading's: in key, in chord, or both.
pub fn label_relation(alternative: &Label, first: &Label) -> (&'static str, &'static str) {
    let same_key = alternative.key == first.key && alternative.tonicized == first.tonicized;
    let same_chord = alternative.chord() == first.chord() && alternative.inversion == first.inversion;
    match (same_key, same_chord) {
        (true, _) => ("chord", chord_relation(alternative, first)),
        (false, true) => ("key", key_relation(alternative, first)),
        (false, false) => ("key and chord", key_relation(alternative, first)),
    }
}

fn chord_relation(alternative: &Label, first: &Label) -> &'static str {
    let (a, b) = (alternative.chord(), first.chord());
    if a == b {
        "another inversion"
    } else if pitch_class(a.root) != pitch_class(b.root) {
        "another root"
    } else if a.quality.triad() == Some(b.quality) || b.quality.triad() == Some(a.quality) {
        "with or without the seventh"
    } else {
        "another quality"
    }
}

fn key_relation(alternative: &Label, first: &Label) -> &'static str {
    let (a, b) = (alternative.reference_key(), first.reference_key());
    if alternative.key == first.key {
        "applied against not"
    } else if alternative.tonicized == Some(first.key) || first.tonicized == Some(alternative.key) {
        "tonicization against modulation"
    } else {
        keys_relation(a, b)
    }
}

/// Names how two keys relate.
fn keys_relation(a: Key, b: Key) -> &'static str {
    let (major, minor) = if a.mode == Mode::Major { (a, b) } else { (b, a) };
    if a == b {
        "same reference key"
    } else if a.tonic == b.tonic {
        "parallel"
    } else if a.mode == b.mode && pitch_class(a.tonic) == pitch_class(b.tonic) {
        "respelled"
    } else if a.mode != b.mode && minor.tonic == major.tonic + 3 {
        "relative"
    } else if (a.tonic - b.tonic).abs() == 1 {
        "a fifth apart"
    } else {
        "other"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_minor_mode_key_three_fifths_up_is_the_relative() {
        assert_eq!(keys_relation(Key::new(0, Mode::Major), Key::new(3, Mode::Minor)), "relative");
    }

    #[test]
    fn the_relative_is_found_from_either_side() {
        assert_eq!(keys_relation(Key::new(3, Mode::Minor), Key::new(0, Mode::Major)), "relative");
    }

    #[test]
    fn a_span_inside_the_first_readings_is_finer() {
        assert_eq!(span_relation((2, 3), (1, 4)), "finer");
    }

    #[test]
    fn a_span_around_the_first_readings_is_coarser() {
        assert_eq!(span_relation((0, 5), (1, 4)), "coarser");
    }
}
