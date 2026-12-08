//! Draws moments of music for a judge, a fixed number from each group of practical verdicts,
//! so that the automatic verdicts can be checked against a musician's.
//!
//! A moment is one frame. Every frame of a group has the same chance, so a judged sample estimates
//! shares of the music, and the same seed on the same engine draws the same moments.

use super::frames::FRAME;
use super::practical::Kind;
use super::practical_tally::PieceExperts;
use super::runner::{BenchPiece, EvalConfig, top_frames};
use crate::diagnose::piece_errors::describe;
use crate::engine::ruleset::RuleSet;
use crate::engine::search::analyze;
use crate::score::slicing::measure_at;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// The groups a sample is drawn from: the verdicts that are not an expert's own label.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize)]
pub enum Stratum {
    Rewritten,
    DefensibleKey,
    DefensibleChord,
    DefensibleKeyAndChord,
    UnexplainedKey,
    UnexplainedChord,
}

pub const STRATA: [Stratum; 6] = [
    Stratum::Rewritten,
    Stratum::DefensibleKey,
    Stratum::DefensibleChord,
    Stratum::DefensibleKeyAndChord,
    Stratum::UnexplainedKey,
    Stratum::UnexplainedChord,
];

impl Stratum {
    pub fn name(self) -> &'static str {
        match self {
            Stratum::Rewritten => "written differently",
            Stratum::DefensibleKey => "defensible: key",
            Stratum::DefensibleChord => "defensible: chord",
            Stratum::DefensibleKeyAndChord => "defensible: key and chord",
            Stratum::UnexplainedKey => "unexplained: key",
            Stratum::UnexplainedChord => "unexplained: chord",
        }
    }

    /// Returns the group that a kind of verdict is drawn in, or `None` for an expert's own label.
    /// An unexplained key counts as such whatever the chord.
    pub fn of(kind: Kind) -> Option<Stratum> {
        Some(match kind {
            Kind::Exact | Kind::SecondExpert => return None,
            Kind::Equivalent | Kind::EquivalentSecond | Kind::SameChord => Stratum::Rewritten,
            Kind::KeyPlacement | Kind::KeyTonicization | Kind::KeyParallel => Stratum::DefensibleKey,
            Kind::ChordBass | Kind::ChordSeventh | Kind::ChordDominant | Kind::ChordFit => {
                Stratum::DefensibleChord
            }
            Kind::KeyAndChord => Stratum::DefensibleKeyAndChord,
            Kind::UnexplainedKey | Kind::UnexplainedKeyAndChord => Stratum::UnexplainedKey,
            Kind::UnexplainedChord | Kind::Unread => Stratum::UnexplainedChord,
        })
    }
}

/// A moment drawn for judging.
#[derive(Clone, Debug, Serialize)]
pub struct Place {
    pub name: String,
    pub piece: String,
    /// Quarter notes from the start of the piece.
    pub time: f64,
    pub measure: String,
    /// Each expert's label at the moment, the main expert's first.
    pub experts: Vec<String>,
    /// The final reading's label at the moment.
    pub engine: String,
    pub stratum: &'static str,
    pub kind: &'static str,
    /// The share of the set's labelled frames in the place's stratum, in percent.
    pub stratum_share: f64,
}

/// A moment that the caller names, to be given the final reading's verdict there.
#[derive(Clone, Debug, Deserialize)]
pub struct Moment {
    pub name: String,
    pub piece: String,
    /// Quarter notes from the start of the piece.
    pub time: f64,
}

/// Returns the final reading's verdict at each of the moments, in their order,
/// leaving out those whose piece is not loaded or that no expert labels.
/// The stratum of an expert's own label is "right", and no stratum's share is given.
pub fn places_at(
    pieces: &[BenchPiece],
    rules: &RuleSet,
    config: &EvalConfig,
    moments: &[Moment],
) -> Vec<Place> {
    let of_piece = |piece: &BenchPiece| -> Vec<(usize, Place)> {
        let wanted: Vec<(usize, &Moment)> =
            moments.iter().enumerate().filter(|(_, m)| m.piece == piece.id).collect();
        if wanted.is_empty() {
            return vec![];
        }
        let top = top_frames(&analyze(&piece.slices, rules, &config.engine), piece);
        let kinds = PieceExperts::new(piece, config).kinds_of(&top);
        let judged = |&(order, moment): &(usize, &Moment)| {
            let frame = (moment.time / FRAME).round() as usize;
            let kind = kinds.get(frame).copied().flatten()?.any;
            let candidate =
                Candidate { rank: 0, piece: 0, frame, kind, engine: describe(top[frame].as_ref()) };
            let stratum = Stratum::of(kind).map_or("right", Stratum::name);
            let named = place(&moment.name, piece, &candidate, (stratum, 0.0));
            Some((order, named))
        };
        wanted.iter().filter_map(judged).collect()
    };
    let mut places: Vec<(usize, Place)> = pieces.par_iter().flat_map_iter(of_piece).collect();
    places.sort_by_key(|(order, _)| *order);
    places.into_iter().map(|(_, place)| place).collect()
}

/// A frame that could be drawn, with the rank that orders the draw.
struct Candidate {
    rank: u64,
    piece: usize,
    frame: usize,
    kind: Kind,
    /// The final reading's label at the frame.
    engine: String,
}

/// Draws `count` moments from each stratum of the final reading's verdicts, at most one from a piece
/// in each stratum, and names them in an order that does not depend on their stratum.
pub fn sample(
    pieces: &[BenchPiece],
    rules: &RuleSet,
    config: &EvalConfig,
    (count, seed): (usize, u64),
) -> Vec<Place> {
    let found: Vec<PieceCandidates> = pieces
        .par_iter()
        .enumerate()
        .map(|(index, piece)| candidates(piece, index, rules, config, seed))
        .collect();
    let frames: u64 = found.iter().map(|f| f.frames).sum();
    let mut chosen: Vec<(Stratum, &Candidate)> = Vec::new();
    for (index, stratum) in STRATA.into_iter().enumerate() {
        let mut best: Vec<&Candidate> = found.iter().filter_map(|f| f.best[index].as_ref()).collect();
        best.sort_by_key(|candidate| candidate.rank);
        chosen.extend(best.into_iter().take(count).map(|candidate| (stratum, candidate)));
    }
    chosen.sort_by_key(|(_, candidate)| mix(seed ^ 0x5EED, candidate.rank, 0));
    let share = |stratum: Stratum| {
        let in_stratum: u64 = found.iter().map(|f| f.in_stratum[stratum as usize]).sum();
        100.0 * in_stratum as f64 / frames.max(1) as f64
    };
    let place_of = |(index, &(stratum, candidate)): (usize, &(Stratum, &Candidate))| {
        let name = format!("P{:03}", index + 1);
        place(&name, &pieces[candidate.piece], candidate, (stratum.name(), share(stratum)))
    };
    chosen.iter().enumerate().map(place_of).collect()
}

/// What one piece contributes to the draw.
struct PieceCandidates {
    /// The frames that the main expert labels.
    frames: u64,
    /// The frames in each stratum.
    in_stratum: [u64; STRATA.len()],
    /// The lowest-ranked frame of each stratum.
    best: [Option<Candidate>; STRATA.len()],
}

fn candidates(
    piece: &BenchPiece,
    index: usize,
    rules: &RuleSet,
    config: &EvalConfig,
    seed: u64,
) -> PieceCandidates {
    let top = top_frames(&analyze(&piece.slices, rules, &config.engine), piece);
    let kinds = PieceExperts::new(piece, config).kinds_of(&top);
    let mut found = PieceCandidates { frames: 0, in_stratum: [0; STRATA.len()], best: Default::default() };
    for (frame, kinds) in kinds.into_iter().enumerate().filter_map(|(frame, k)| Some((frame, k?))) {
        found.frames += 1;
        let Some(stratum) = Stratum::of(kinds.any) else {
            continue;
        };
        found.in_stratum[stratum as usize] += 1;
        let rank = mix(seed, id_hash(&piece.id), frame as u64);
        let best = &mut found.best[stratum as usize];
        if best.as_ref().is_none_or(|b| rank < b.rank) {
            let engine = describe(top[frame].as_ref());
            *best = Some(Candidate { rank, piece: index, frame, kind: kinds.any, engine });
        }
    }
    found
}

fn place(
    name: &str,
    piece: &BenchPiece,
    candidate: &Candidate,
    (stratum, stratum_share): (&'static str, f64),
) -> Place {
    let time = candidate.frame as f64 * FRAME;
    Place {
        name: name.to_string(),
        piece: piece.id.clone(),
        time,
        measure: piece.measures[measure_at(&piece.measures, time)].number.clone(),
        experts: piece
            .analyses
            .iter()
            .map(|(_, labels)| describe(labels[candidate.frame].as_ref()))
            .collect(),
        engine: candidate.engine.clone(),
        stratum,
        kind: candidate.kind.name(),
        stratum_share,
    }
}

/// Hashes a piece's id (FNV-1a), so that a piece's rank does not depend on which other pieces are loaded.
fn id_hash(id: &str) -> u64 {
    id.bytes().fold(0xCBF2_9CE4_8422_2325, |hash, byte| (hash ^ byte as u64).wrapping_mul(0x0100_0000_01B3))
}

/// Mixes the seed with a piece and a frame into a rank (the SplitMix64 finalizer).
fn mix(seed: u64, piece: u64, frame: u64) -> u64 {
    let mut value = seed ^ piece.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ frame.rotate_left(24);
    for (shift, factor) in [(30, 0xBF58_476D_1CE4_E5B9_u64), (27, 0x94D0_49BB_1331_11EB)] {
        value = (value ^ (value >> shift)).wrapping_mul(factor);
    }
    value ^ (value >> 31)
}
