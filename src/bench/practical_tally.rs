//! Judges the readings of a piece frame by frame and counts their practical verdicts.

use super::equivalence::ExpertView;
use super::equivalence_detail::JudgedReading;
use super::frames::LabelRuns;
use super::practical::{ExpertRuns, Kind, ReadingRuns, kind_against};
use super::practical_chord::ChordPlace;
use super::practical_counts::{DELAYS, FrameKinds, PracticalCounts};
use super::runner::{BenchPiece, EvalConfig, now_frames};
use crate::engine::search::Analysis;
use crate::theory::label::Label;

/// The experts of a piece, the main one first, ready to judge readings against.
pub struct PieceExperts<'a> {
    piece: &'a BenchPiece,
    views: Vec<ExpertView<'a>>,
    runs: Vec<LabelRuns>,
}

impl<'a> PieceExperts<'a> {
    pub fn new(piece: &'a BenchPiece, config: &EvalConfig) -> PieceExperts<'a> {
        let indices = 0..piece.analyses.len();
        PieceExperts {
            piece,
            views: indices.map(|index| piece.expert_view(index, config.judging())).collect(),
            runs: piece.analyses.iter().map(|(_, labels)| LabelRuns::new(labels)).collect(),
        }
    }

    /// Returns the verdicts on the reading at each frame, or `None` where the main expert gives no label.
    pub fn kinds_of(&self, labels: &[Option<Label>]) -> Vec<Option<FrameKinds>> {
        let (reading, runs) = (JudgedReading::new(labels), LabelRuns::new(labels));
        let judged = ReadingRuns { reading: &reading, runs: &runs };
        (0..labels.len()).map(|frame| self.kinds_at(&judged, frame)).collect()
    }

    fn kinds_at(&self, judged: &ReadingRuns, frame: usize) -> Option<FrameKinds> {
        let place = ChordPlace { sounds: &self.piece.sounds, frame };
        let against = |index: usize| {
            let expert = ExpertRuns { view: &self.views[index], runs: &self.runs[index] };
            kind_against(&expert, judged, &place)
        };
        let main = against(0)?;
        let others = (1..self.views.len()).filter_map(against).map(Kind::from_another_expert);
        let any = others.fold(main, |best, kind| if kind.category() < best.category() { kind } else { best });
        Some(FrameKinds { main, any })
    }

    /// Reports whether one of the labels is an expert's label at the frame, or an equivalent of it.
    pub fn is_offered(&self, offered: &[Label], frame: usize) -> bool {
        self.views.iter().any(|view| offered.iter().any(|label| view.credit(label, frame).is_some()))
    }
}

/// Counts the practical verdicts on the final reading and on the reading at the time at each of `DELAYS`,
/// and on the second expert's labels where the piece has them.
pub fn practical_counts(
    analysis: &Analysis,
    piece: &BenchPiece,
    (top, offered): (&[Option<Label>], &[Vec<Label>]),
    config: &EvalConfig,
) -> PracticalCounts {
    let experts = PieceExperts::new(piece, config);
    let mut counts = PracticalCounts::default();
    for (frame, kinds) in experts.kinds_of(top).into_iter().enumerate() {
        if let Some(kinds) = kinds {
            counts.add_final(kinds, experts.is_offered(&offered[frame], frame));
        }
    }
    for (index, delay) in DELAYS.into_iter().enumerate() {
        let delayed = EvalConfig { offer_lag: delay, ..config.clone() };
        let now = now_frames(analysis, piece, top.len(), &delayed);
        for kinds in experts.kinds_of(&now).into_iter().flatten() {
            counts.add_at_time(index, kinds);
        }
    }
    if let Some((_, second)) = piece.analyses.get(1) {
        let both = |(frame, kinds): (usize, Option<FrameKinds>)| kinds.filter(|_| second[frame].is_some());
        experts.kinds_of(second).into_iter().enumerate().filter_map(both).for_each(|k| counts.add_peer(k));
    }
    counts
}
