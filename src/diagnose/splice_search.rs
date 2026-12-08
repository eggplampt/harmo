//! Finds where the search lost the analyst's segmentation of a missed chord:
//! whether a hypothesis holding the analyst's chord, opened within a sixteenth of the onset,
//! was still in the beam at the chord's last slice, from which a new segment at the analyst's next change
//! could have opened after it; and if not, when and by which limit its last holders were pruned.

use super::missed_chord::ONSET_REACH;
use crate::engine::model::{ChordSegment, KeyHypothesisId};
use crate::engine::pruning::PruneCause;
use crate::engine::rule::Layer;
use crate::engine::ruleset::RuleSet;
use crate::engine::search::Analysis;
use crate::score::slicing::Slice;
use crate::theory::chord::Chord;
use serde::Serialize;

/// What became of the hypotheses holding the analyst's chord from its onset.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub enum Fate {
    /// One was in the beam at the chord's last slice, `gap` below the best.
    /// `left_on_time` tells whether a hypothesis in the beam at the next slice opened a segment there after one.
    HeldAtEnd { gap: f32, left_on_time: bool },
    /// The last were pruned `after` quarter notes after the onset, `gap` below the best,
    /// by the beam width or by the limit on chord hypotheses.
    Pruned { by_width: bool, after: f64, gap: f32 },
    /// None was held, and the limit on candidates dropped a reading of the chord at the onset's slice.
    CutAtProposal,
    /// None was held, and none was dropped at proposal.
    /// `proposed` tells whether the chord rules proposed the chord at the onset's slice,
    /// and `opened_later` whether a hypothesis in the beam opened it later within the span.
    NeverHeld { proposed: bool, opened_later: bool },
}

/// The analyst's chord, where it begins, and the slices it spans.
pub struct AnalystChord {
    pub chord: Chord,
    pub onset: f64,
    /// Index of its first slice and one past its last.
    pub span: (usize, usize),
}

/// Follows the hypotheses holding the analyst's chord from its onset through the beams over its span.
/// Requires an analysis run with `Config::record_pruning`.
pub fn fate(analysis: &Analysis, (slices, rules): (&[Slice], &RuleSet), analyst: &AnalystChord) -> Fate {
    let layers = &analysis.layers;
    let holds = |segment: &ChordSegment| {
        segment.chord == analyst.chord
            && (slices[segment.start as usize].start - analyst.onset).abs() <= ONSET_REACH + 1e-6
    };
    let (first, end) = analyst.span;
    let best_score =
        |slice: usize| layers.key.ranking(slice).and_then(|r| r.first()).map(|h| layers.score(h));
    let holder = |slice: usize| {
        let beam = layers.key.ranking(slice)?;
        beam.iter().find(|&h| holds(&layers.chord_hypothesis_of(h).unit))
    };
    if let Some(h) = holder(end - 1) {
        let gap = best_score(end - 1).unwrap_or(0.0) - layers.score(h);
        let left_on_time = end < slices.len() && leaves_at(analysis, end, &holds);
        return Fate::HeldAtEnd { gap, left_on_time };
    }
    let opening = first.saturating_sub(1);
    let pruned = (opening..end).rev().find_map(|slice| {
        let record = analysis.pruned.get(slice)?.iter().find(|p| holds(&p.segment.heard))?;
        Some((slice, record))
    });
    if let Some((slice, record)) = pruned {
        let by_width = record.cause == PruneCause::Width { layer: Layer::Key };
        let gap = best_score(slice).unwrap_or(record.score) - record.score;
        return Fate::Pruned { by_width, after: slices[slice].start - analyst.onset, gap };
    }
    let cut = analysis.candidate_cuts.get(first);
    if cut.is_some_and(|cut| cut.drops(|reading| reading.chord == analyst.chord)) {
        Fate::CutAtProposal
    } else {
        let proposed = rules.chord.propose(&slices[first]).contains(&analyst.chord);
        let opens_in_span = |segment: &ChordSegment| {
            segment.chord == analyst.chord && (first..end).contains(&(segment.start as usize))
        };
        let opened_later = (first..end).any(|slice| {
            let beam = layers.key.ranking(slice);
            beam.is_some_and(|b| b.iter().any(|h| opens_in_span(&layers.chord_hypothesis_of(h).unit)))
        });
        Fate::NeverHeld { proposed, opened_later }
    }
}

/// Reports whether a hypothesis in the beam at `slice` opened a segment there after a segment that `holds` accepts.
fn leaves_at(analysis: &Analysis, slice: usize, holds: &dyn Fn(&ChordSegment) -> bool) -> bool {
    let layers = &analysis.layers;
    let opened_after_holder = |h: KeyHypothesisId| {
        let previous = layers.key.get(h).previous;
        layers.chord_hypothesis_of(h).unit.start as usize == slice
            && previous != KeyHypothesisId::NONE
            && holds(&layers.chord_hypothesis_of(previous).unit)
    };
    layers.key.ranking(slice).is_some_and(|beam| beam.iter().any(opened_after_holder))
}
