//! Judges the readings of a piece frame by frame and counts their practical verdicts.

use super::equivalence::{Credit, ExpertView, Judging};
use super::equivalence_detail::JudgedReading;
use super::frames::LabelRuns;
use super::practical::{Category, ExpertRuns, Kind, ReadingRuns, Refinements, kind_against};
use super::practical_chord::ChordPlace;
use super::practical_counts::{DELAYS, FrameKinds, PracticalCounts};
use super::practical_key::key_category;
use super::runner::{BenchPiece, EvalConfig, now_frames};
use crate::engine::search::Analysis;
use crate::theory::label::Label;

/// The experts of a piece, the main one first, ready to judge readings against.
pub struct PieceExperts<'a> {
    piece: &'a BenchPiece,
    views: Vec<ExpertView<'a>>,
    /// The same experts, judging alternatives: the readings offered after the first.
    alternative_views: Vec<ExpertView<'a>>,
    runs: Vec<LabelRuns>,
    refinements: Refinements,
}

impl<'a> PieceExperts<'a> {
    pub fn new(piece: &'a BenchPiece, config: &EvalConfig) -> PieceExperts<'a> {
        let views_judging = |judging: Judging| -> Vec<ExpertView<'a>> {
            (0..piece.analyses.len()).map(|index| piece.expert_view(index, judging)).collect()
        };
        PieceExperts {
            piece,
            views: views_judging(config.judging()),
            alternative_views: views_judging(Judging { alternative: true, ..config.judging() }),
            runs: piece.analyses.iter().map(|(_, labels)| LabelRuns::new(labels)).collect(),
            refinements: Refinements::ADOPTED,
        }
    }

    /// Returns the same experts judging by other refinements of the rules.
    pub fn with(self, refinements: Refinements) -> PieceExperts<'a> {
        PieceExperts { refinements, ..self }
    }

    /// Returns the verdicts on the reading at each frame, or `None` where the main expert gives no label.
    pub fn kinds_of(&self, labels: &[Option<Label>]) -> Vec<Option<FrameKinds>> {
        self.kinds_as(labels, false)
    }

    /// Returns the verdicts on the labels at each frame, judged as alternatives where `alternative` holds.
    fn kinds_as(&self, labels: &[Option<Label>], alternative: bool) -> Vec<Option<FrameKinds>> {
        let (reading, runs) = (JudgedReading::new(labels), LabelRuns::new(labels));
        let judged = ReadingRuns { reading: &reading, runs: &runs };
        (0..labels.len()).map(|frame| self.kinds_at(&judged, frame, alternative)).collect()
    }

    /// Returns the experts' views that judge a reading, or an alternative where `alternative` holds.
    fn views(&self, alternative: bool) -> &[ExpertView<'a>] {
        if alternative { &self.alternative_views } else { &self.views }
    }

    fn kinds_at(&self, judged: &ReadingRuns, frame: usize, alternative: bool) -> Option<FrameKinds> {
        let fit_at_frame = self.refinements.fit_at_frame;
        let place = ChordPlace { sounds: &self.piece.sounds, frame, fit_at_frame };
        let views = self.views(alternative);
        let against = |index: usize| {
            let expert = ExpertRuns { view: &views[index], runs: &self.runs[index] };
            kind_against(&expert, judged, &place, self.refinements)
        };
        let main = against(0)?;
        let others = (1..views.len()).filter_map(against).map(Kind::from_another_expert);
        let any = others.fold(main, |best, kind| if kind.category() < best.category() { kind } else { best });
        Some(FrameKinds { main, any })
    }

    /// Returns the verdict on each reading offered at each frame, the first reading first,
    /// or nothing where the main expert gives no label.
    ///
    /// The readings of one rank are judged together as a reading of the piece, so that the rules
    /// that look at a label's neighbours see the labels offered beside it at the same rank.
    /// A label also counts as right or written differently wherever it is credited on its own.
    /// The readings after the first are judged as alternatives.
    pub fn offered_kinds(&self, offered: &[Vec<Label>]) -> Vec<Vec<Kind>> {
        let ranks = offered.iter().map(Vec::len).max().unwrap_or(0);
        let mut kinds: Vec<Vec<Kind>> = vec![Vec::new(); offered.len()];
        for rank in 0..ranks {
            let labels: Vec<Option<Label>> = offered.iter().map(|at| at.get(rank).copied()).collect();
            let judged = self.kinds_as(&labels, rank > 0);
            for (frame, label) in labels.iter().enumerate() {
                if let (Some(label), Some(in_reading)) = (label, judged[frame]) {
                    kinds[frame].push(self.better(in_reading.any, label, (frame, rank > 0)));
                }
            }
        }
        kinds
    }

    /// Returns the equivalence that credits the reading at each frame, against any expert,
    /// or `None` where no equivalence credits it. A label credited on its own counts, as in `offered_kinds`.
    pub fn credits_of(&self, labels: &[Option<Label>]) -> Vec<Option<Credit>> {
        self.credits_as(labels, false)
    }

    fn credits_as(&self, labels: &[Option<Label>], alternative: bool) -> Vec<Option<Credit>> {
        let reading = JudgedReading::new(labels);
        let views = self.views(alternative);
        let credit = |(frame, label): (usize, &Option<Label>)| {
            let label = label.as_ref()?;
            let in_reading = views.iter().filter_map(|view| view.credit_in(&reading, frame));
            let alone = views.iter().filter_map(|view| view.credit(label, frame));
            in_reading.chain(alone).find(|credit| *credit != Credit::Exact)
        };
        labels.iter().enumerate().map(credit).collect()
    }

    /// Returns the equivalence that credits each reading offered at each frame, the first reading first,
    /// judged as `offered_kinds` judges it, or `None` for a reading that no equivalence credits.
    pub fn offered_credits(&self, offered: &[Vec<Label>]) -> Vec<Vec<Option<Credit>>> {
        let ranks = offered.iter().map(Vec::len).max().unwrap_or(0);
        let mut credits: Vec<Vec<Option<Credit>>> = vec![Vec::new(); offered.len()];
        for rank in 0..ranks {
            let labels: Vec<Option<Label>> = offered.iter().map(|at| at.get(rank).copied()).collect();
            for (frame, credit) in self.credits_as(&labels, rank > 0).into_iter().enumerate() {
                if labels[frame].is_some() {
                    credits[frame].push(credit);
                }
            }
        }
        credits
    }

    /// Returns the verdict of a label that is credited on its own at the frame, where that is better,
    /// judging it as an alternative where that holds.
    fn better(&self, kind: Kind, label: &Label, (frame, alternative): (usize, bool)) -> Kind {
        let credits = self.views(alternative).iter().filter_map(|view| view.credit(label, frame));
        let alone =
            credits.map(|credit| if credit == Credit::Exact { Kind::Exact } else { Kind::Equivalent });
        alone.chain([kind]).min_by_key(|kind| kind.category()).unwrap_or(kind)
    }

    /// Returns the category of the key alone of the reading at each frame, the best against any expert,
    /// or `None` where the main expert gives no label.
    pub fn key_categories_of(&self, labels: &[Option<Label>]) -> Vec<Option<Category>> {
        self.key_categories_as(labels, false)
    }

    fn key_categories_as(&self, labels: &[Option<Label>], alternative: bool) -> Vec<Option<Category>> {
        let reading = JudgedReading::new(labels);
        let related = self.refinements.related_keys;
        let views = self.views(alternative);
        let at = |frame: usize| {
            key_category(&views[0], &reading, frame, related)?;
            views.iter().filter_map(|view| key_category(view, &reading, frame, related)).min()
        };
        (0..labels.len()).map(at).collect()
    }

    /// Reports whether the main expert gives a label at the frame.
    pub fn is_labelled(&self, frame: usize) -> bool {
        self.views[0].labels.get(frame).is_some_and(Option::is_some)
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
    experts.key_categories_of(top).into_iter().flatten().for_each(|category| counts.add_key(category));
    for (frame, kinds) in experts.offered_kinds(offered).iter().enumerate() {
        if experts.is_labelled(frame) {
            counts.add_offered(kinds);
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

#[path = "practical_tally_layers.rs"]
mod layers;
pub use layers::OfferedVerdict;
