//! One slice of the search: the hypotheses it proposes before pruning, timed layer by layer.

use super::bass::Bass;
use super::candidate_cut::CandidateCut;
use super::continuations::{continuations, extend_chord_hypotheses};
use super::exits::{ChordExits, Exits, Predecessor};
use super::hypothesis::Hypothesis;
use super::model::{ChordHypothesisId, KeyHypothesisId};
use super::moment::Moment;
use super::parents::Level;
use super::pending::{Pending, PendingChordHypothesisId};
use super::proposals::{Opening, Proposals, propose, propose_chords};
use super::ruleset::RuleSet;
use super::search::Config;
use super::search_timing::{SearchPart, Stopwatch};
use std::collections::HashMap;
use std::ops::Range;

/// The search's rules and settings, and the time it has spent on each part so far.
pub struct Search<'a> {
    pub rules: &'a RuleSet,
    pub config: &'a Config,
    pub stopwatch: Stopwatch,
}

impl Search<'_> {
    /// Proposes the hypotheses of one slice: every hypothesis in the beam, or held beside it
    /// at another level of detail, extended by the slice,
    /// and every new reading of the slice opened after the hypotheses that lead into it best.
    /// Also returns the readings that the limit on candidates dropped, when they are recorded.
    pub fn step(
        &mut self,
        moment: &Moment,
        beam: &[KeyHypothesisId],
        detail: &[KeyHypothesisId],
    ) -> (Pending, Option<CandidateCut>) {
        let mut proposals = self.propose(moment);
        let held: Vec<KeyHypothesisId> = beam.iter().chain(detail).copied().collect();
        let mut exits = self.exits(moment, &held, &proposals);
        exits.detail_start = exits.keys.len() - detail.len();
        let mut pending = self.extend(moment, &held, beam.len());
        self.open(&mut pending, moment, &proposals, &exits);
        (pending, proposals.cut.take())
    }

    fn propose(&mut self, moment: &Moment) -> Proposals {
        let chords = propose_chords(moment, self.rules);
        self.stopwatch.lap(SearchPart::Chord);
        let proposals = propose(chords, moment, self.rules, self.config);
        self.stopwatch.lap(SearchPart::Key);
        proposals
    }

    fn exits(&mut self, moment: &Moment, beam: &[KeyHypothesisId], proposals: &Proposals) -> Exits {
        let chord_exits = ChordExits::of(moment, beam, &proposals.chords, self.rules);
        self.stopwatch.lap(SearchPart::Chord);
        let exits = chord_exits.with_keys(moment, beam, self.rules);
        self.stopwatch.lap(SearchPart::Key);
        exits
    }

    /// Extends the held hypotheses, of which the first `beam_len` are the beam and the rest
    /// are at another level of detail.
    fn extend(&mut self, moment: &Moment, held: &[KeyHypothesisId], beam_len: usize) -> Pending {
        let chords = extend_chord_hypotheses(moment, held, self.rules);
        self.stopwatch.lap(SearchPart::Chord);
        let beam_count = chords.reads[..beam_len].iter().map(|reads| reads.len()).sum();
        let mut pending = continuations(moment, held, chords, self.rules);
        pending.detail.hypotheses = pending.key.hypotheses.split_off(beam_count);
        self.stopwatch.lap(SearchPart::Key);
        pending
    }

    /// Adds a hypothesis for each new reading after each hypothesis that it opens after.
    fn open(&mut self, pending: &mut Pending, moment: &Moment, proposals: &Proposals, exits: &Exits) {
        let predecessors = |opening| exits.predecessors(opening, moment, self.rules, self.config).into_iter();
        let leads: Vec<(&Opening, Predecessor)> =
            proposals.openings.iter().flat_map(|o| predecessors(o).map(move |p| (o, p))).collect();
        self.stopwatch.lap(SearchPart::Key);
        let mut opened =
            Opened { proposals, exits, slice: moment.index as u32, chord_hypotheses: HashMap::new() };
        let reads: Vec<Range<u32>> = leads
            .iter()
            .map(|(opening, predecessor)| opened.chord_hypothesis(pending, opening, predecessor))
            .collect();
        self.stopwatch.lap(SearchPart::Chord);
        for ((opening, predecessor), all_reads) in leads.into_iter().zip(reads) {
            let parent = exits.keys[predecessor.exit].hypothesis;
            let (unit, score) = (opening.reading.function, predecessor.score.key + opening.fit.key);
            let proposed = match predecessor.level {
                Level::Beam => &mut pending.key,
                Level::Detail => &mut pending.detail,
            };
            for reads in all_reads.map(PendingChordHypothesisId::new) {
                proposed.add(Hypothesis { parent, previous: parent, reads, unit, score });
            }
        }
        self.stopwatch.lap(SearchPart::Key);
    }
}

/// The new chord segments opened on one slice. Each new segment is heard in a new chord hypothesis,
/// shared by every new segment of the same chord after the same chord hypothesis.
struct Opened<'a> {
    proposals: &'a Proposals,
    exits: &'a Exits,
    slice: u32,
    /// The new chord hypothesis for each chord hypothesis left, each proposed chord, by its index,
    /// and each level of detail.
    chord_hypotheses: HashMap<(ChordHypothesisId, usize, Level), Range<u32>>,
}

impl Opened<'_> {
    /// Returns the chord hypothesis in which the opening's chord opens after the predecessor's chord hypothesis.
    fn chord_hypothesis(
        &mut self,
        pending: &mut Pending,
        opening: &Opening,
        predecessor: &Predecessor,
    ) -> Range<u32> {
        let chord_exit = &self.exits.chords[self.exits.keys[predecessor.exit].chord_exit];
        let unit = self.proposals.chords[opening.chord_index].segment;
        let reads = self.slice;
        self.chord_hypotheses
            .entry((chord_exit.chord_hypothesis, opening.chord_index, predecessor.level))
            .or_insert_with(|| {
                let score = predecessor.score.chord + opening.fit.chord;
                let parent = chord_exit.chord_hypothesis;
                let hypothesis = Hypothesis { parent, previous: parent, reads, unit, score };
                pending.chord.add_with_rivals(hypothesis, &Bass::default())
            })
            .clone()
    }
}
