//! Splices the analyst's chord into the reading ranked first at the end at each missed chord of a piece
//! (see `splice` and `splice_search`) and records what each finds, with where the chord lies.

use super::missed_chord::{MissedChord, find_missed_chords};
use super::piece_context::PieceContext;
use super::splice::{Splice, SpliceSite, best_splice, covering};
use super::splice_search::{AnalystChord, Fate, fate};
use crate::bench::equivalence::Credit;
use crate::bench::equivalence_detail::JudgedReading;
use crate::bench::frames::FRAME;
use crate::bench::runner::{BenchPiece, EvalConfig};
use crate::engine::path_score::{heard_by, path_of};
use crate::engine::ruleset::RuleSet;
use crate::score::slicing::{Slice, measure_at};
use crate::theory::label::Label;
use rayon::prelude::*;
use serde::Serialize;
use std::collections::BTreeMap;

/// What splicing found at one missed chord.
#[derive(Clone, Debug, Serialize)]
pub struct SpliceRecord {
    pub piece: String,
    pub sets: Vec<String>,
    pub measure: String,
    /// The onset's beat in its measure, counted from 1 in the time signature's beat unit.
    pub beat: f64,
    /// The chord's length in quarter notes.
    pub length: f64,
    /// Its frames where the analysts agree and the reading ranked first at the end has another root.
    pub frames: usize,
    pub metric_level: u8,
    pub key_right: bool,
    /// Whether full eq's level-of-detail equivalence credits any of those frames.
    pub detail: bool,
    /// The analyst's labels from the one before the chord to the one after it, as key:figure.
    pub analyst: Vec<String>,
    /// The first-ranked reading's labels over the same frames.
    pub top: Vec<String>,
    pub outcome: Outcome,
}

#[derive(Clone, Debug, Serialize)]
pub enum Outcome {
    /// The rules allow the analyst's chord in no function in the first-ranked reading's key.
    Unreadable,
    /// The chord does not span a whole slice.
    NoSlice,
    Scored {
        delta: f32,
        /// Each rule's score along the reading ranked first at the end less that along the spliced path.
        shares: BTreeMap<&'static str, f32>,
        top_changes_inside: bool,
        fate: Fate,
    },
}

pub fn probe(pieces: &[BenchPiece], rules: &RuleSet, config: &EvalConfig) -> Vec<SpliceRecord> {
    pieces.par_iter().flat_map_iter(|piece| probe_piece(piece, rules, config)).collect()
}

fn probe_piece(piece: &BenchPiece, rules: &RuleSet, config: &EvalConfig) -> Vec<SpliceRecord> {
    let context = PieceContext::new(piece, rules, config);
    let missed = find_missed_chords(context.main_frames(), &context.top, |f| !context.is_disagreement(f));
    let view = piece.expert_view(0, context.judging);
    let reading = JudgedReading::new(&context.top);
    let is_detail = |f: usize| view.credit_in(&reading, f) == Some(Credit::Detail);
    let record = |chord: &MissedChord| {
        let outcome = outcome(&context, chord, rules);
        let onset = chord.onset as f64 * FRAME;
        let measure = &piece.measures.get(measure_at(&piece.measures, onset));
        let beat_unit = measure.map_or(1.0, |m| 4.0 / m.beat_type as f64);
        let first = chord.frames[0];
        SpliceRecord {
            piece: piece.id.clone(),
            sets: piece.sets.clone(),
            measure: context.measure_of(chord.onset),
            beat: 1.0 + measure.map_or(0.0, |m| onset - m.start) / beat_unit,
            length: chord.length(),
            frames: chord.frames.len(),
            metric_level: piece.slices[context.frame_slices[chord.onset]].metric_level,
            key_right: context.main_frames()[first].map(|l| l.key) == context.top[first].map(|l| l.key),
            detail: chord.frames.iter().any(|&f| is_detail(f)),
            analyst: label_runs(context.main_frames(), chord),
            top: label_runs(&context.top, chord),
            outcome,
        }
    };
    missed.iter().map(record).collect()
}

fn outcome(context: &PieceContext, chord: &MissedChord, rules: &RuleSet) -> Outcome {
    let (analysis, slices) = (&context.analysis, &context.piece.slices);
    let onset = chord.onset as f64 * FRAME;
    let span = (nearest_slice(slices, onset), nearest_slice(slices, chord.end as f64 * FRAME));
    let (Some(&(best, _)), true) = (analysis.settled.first(), span.0 < span.1) else {
        return Outcome::NoSlice;
    };
    let label = context.main_frames()[chord.onset].expect("a missed chord's onset is labeled");
    let top = path_of(analysis, slices, best);
    let first = covering(&top, span.0);
    let last_of_first = analysis.layers.key.path_back(best).nth(top.len() - 1 - first).expect("on the path");
    let truncated = (span.0 > 0).then(|| heard_by(&analysis.layers, last_of_first, span.0 - 1));
    let site = SpliceSite { slices, top: &top, span, chord: label.chord(), truncated };
    let Some(Splice { delta, shares, top_changes_inside }) = best_splice(&site, rules) else {
        return Outcome::Unreadable;
    };
    let fate = fate(analysis, (slices, rules), &AnalystChord { chord: label.chord(), onset, span });
    Outcome::Scored { delta, shares, top_changes_inside, fate }
}

/// Returns the index of the slice that begins nearest `time`, or the number of slices at or past the end.
fn nearest_slice(slices: &[Slice], time: f64) -> usize {
    let after = slices.partition_point(|s| s.start < time - 1e-6);
    let is_nearer_before =
        after > 0 && (after == slices.len() || time - slices[after - 1].start < slices[after].start - time);
    let end = slices.last().map_or(0.0, |s| s.start + s.duration);
    if time >= end - 1e-6 {
        slices.len()
    } else if is_nearer_before {
        after - 1
    } else {
        after
    }
}

/// Returns the distinct labels in order over the chord's frames and the frames just before and after it.
fn label_runs(labels: &[Option<Label>], chord: &MissedChord) -> Vec<String> {
    let frames = chord.onset.saturating_sub(1)..(chord.end + 1).min(labels.len());
    let mut runs: Vec<String> = Vec::new();
    for label in labels[frames].iter() {
        let name = label.map_or("-".to_string(), |l| format!("{}:{}", l.key.name(), l.figure()));
        if runs.last() != Some(&name) {
            runs.push(name);
        }
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::test_layers::i_v_i;

    #[test]
    fn a_time_between_two_slices_goes_to_the_nearer() {
        assert_eq!(nearest_slice(&i_v_i(), 1.25), 1);
    }

    #[test]
    fn the_end_of_the_score_is_past_the_last_slice() {
        assert_eq!(nearest_slice(&i_v_i(), 3.0), 3);
    }
}
