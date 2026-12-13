//! The hooks of the key layer. What they receive is in `contexts.rs`.

use crate::engine::key::contexts::{
    KeyCloseContext, KeyDepartureContext, KeyHistory, KeySliceContext, KeyTransitionContext,
};
use crate::engine::model::{Function, Reading};
use crate::score::slicing::Slice;
use crate::theory::chord::Chord;
use crate::theory::key::Key;

pub type ProposeKeysFn = fn(&Slice) -> Vec<Key>;
pub type InterpretFn = fn(Key, Chord) -> Vec<Function>;
/// Scoring hooks receive the context and the values of their rule's parameters.
pub type KeySliceFn = fn(&KeySliceContext, &[f64]) -> f32;
pub type KeyTransitionFn = fn(&KeyTransitionContext, &[f64]) -> f32;
pub type KeyDepartureFn = fn(&KeyDepartureContext, &[f64]) -> f32;
pub type KeyCloseFn = fn(&KeyCloseContext, &[f64]) -> f32;
/// Returns a rival reading of a slice for a candidate reading of it, or `None`.
pub type RivalCandidateFn = fn(&Reading, &Slice, &[f64]) -> Option<RivalCandidate>;
/// Reports whether a reading may open a new segment after an interpretation (a hard constraint).
pub type AdmitFn = fn(&KeyAdmitContext, &[f64]) -> bool;

/// What a rule that admits readings knows of the interpretation before a new segment:
/// the key it holds once its last segment closes, and whether a chord whose notes all lie in that key's scale
/// has sounded in the key's area.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HeldKey {
    pub key: Key,
    pub diatonic_heard: bool,
}

/// What an admission hook receives: the key held before a new segment, `None` at the start of the piece,
/// and the reading proposed for the segment.
pub struct KeyAdmitContext<'a> {
    pub held: Option<HeldKey>,
    pub next: &'a Reading,
}

/// Returns how a history hears the optional members of the chords of the recent music.
pub type OptionalMembersFn = fn(&KeyRecentContext, &[f64]) -> OptionalMembers;

/// What an optional-members hook receives: a history, the slice heard now, and how many quarter notes back from it
/// the recent music reaches.
pub struct KeyRecentContext<'a> {
    pub history: KeyHistory<'a>,
    pub now: usize,
    pub window: f64,
}

/// How a history hears the chords of the recent music, for keeping apart parents that differ only in members of
/// those chords that a hearing may hold or leave out (`Config::seventh_parent_margin`). Each bit stands for one
/// segment, latest first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OptionalMembers {
    /// A fingerprint of what every hearing kept apart from this one must share with it.
    pub shared: u64,
    /// Set where the segment's chord is heard with its optional member.
    pub held: u32,
    /// Set where that member has sounded in the segment.
    pub sounded: u32,
    /// Set where that member sounds so plainly that no hearing that leaves it out is kept apart.
    pub fixed: u32,
}

impl OptionalMembers {
    /// Reports whether this hearing shares what `best` hears and differs from it only by holding optional members
    /// that have sounded, or, where `omits` is true, by leaving out members that `best` holds and that do not
    /// sound plainly.
    pub fn differs_only_in_sounded(&self, best: &OptionalMembers, omits: bool) -> bool {
        let added = self.held & !best.held;
        let left_out = best.held & !self.held;
        let may_leave_out = omits && left_out & best.fixed == 0;
        self.shared == best.shared && (may_leave_out || left_out == 0) && added & !self.sounded == 0
    }
}

/// A rival reading that a rule names for a candidate reading.
#[derive(Clone, Copy, Debug)]
pub struct RivalCandidate {
    pub reading: Reading,
    /// How far below its fit to the slice the rival scores when the candidate limit would have dropped it
    /// and it is kept only as a rival.
    pub cost: f32,
}

#[derive(Clone, Copy)]
pub enum KeyHook {
    /// Proposes keys in which a new segment opening on this slice might be read.
    Propose(ProposeKeysFn),
    /// Lists the ways a chord can function in a key.
    Interpret(InterpretFn),
    /// Scores how well one slice fits a reading.
    Slice(KeySliceFn),
    /// Scores opening a new segment after the previous one.
    Transition(KeyTransitionFn),
    /// Scores opening a new segment in a different key from the previous one,
    /// from the hypothesis and the slice alone. Since the new reading plays no part,
    /// the engine scores it once per hypothesis and slice instead of once per new reading.
    Departure(KeyDepartureFn),
    /// Scores a segment once its extent is known.
    Close(KeyCloseFn),
    /// Names a rival reading of a slice for each candidate reading kept for a segment opening on it.
    /// When the proposers and interpreters produce the rival reading
    /// but its fit to the slice falls below the candidate limit, it is kept as a candidate as well,
    /// scored below its fit by the rival's cost.
    RivalCandidate(RivalCandidateFn),
    /// Decides whether a reading may open a new segment after an interpretation, from the key it holds.
    /// A reading that no interpretation held admits is not proposed, and a reading opens only after
    /// the interpretations that admit it.
    Admit(AdmitFn),
    /// Says how a history hears the optional members of the recent chords, so that a new reading also opens after
    /// the best hypotheses that differ from its best parent only in those (`parents::optional`). Only the first
    /// rule with this hook is read.
    OptionalMembers(OptionalMembersFn),
}

impl KeyHook {
    pub fn kind(&self) -> &'static str {
        match self {
            KeyHook::Propose(_) => "key_propose",
            KeyHook::Interpret(_) => "key_interpret",
            KeyHook::Slice(_) => "key_slice",
            KeyHook::Transition(_) => "key_transition",
            KeyHook::Departure(_) => "key_departure",
            KeyHook::Close(_) => "key_close",
            KeyHook::RivalCandidate(_) => "key_rival_candidate",
            KeyHook::Admit(_) => "key_admit",
            KeyHook::OptionalMembers(_) => "key_optional_members",
        }
    }
}
