//! What the search holds of an analyst's inversion, for the round 17 bass probe.

use super::offer_layer::OfferLayer;
use super::runner::EvalConfig;
use crate::diagnose::beam_absence::Absence;
use crate::diagnose::missing_reading::{MissingReason, missing_reason};
use crate::diagnose::piece_context::PieceContext;
use crate::theory::label::Label;

/// Whether the beam two quarter notes after the frame holds the analyst's chord (root, quality and
/// inversion) for the frame's slice, at what rank among its distinct chords, and otherwise why not.
pub fn chord_held(
    context: &PieceContext,
    (analyst, frame): (usize, usize),
    label: &Label,
    config: &EvalConfig,
) -> String {
    let reason = match missing_reason(context, (analyst, frame), (OfferLayer::Chord, label), config) {
        MissingReason::BelowCutoff(place) if place.rank == 1 => "held, leads",
        MissingReason::BelowCutoff(place) if place.rank <= 4 => "held, rank 2-4",
        MissingReason::BelowCutoff(_) => "held, rank 5+",
        MissingReason::Unproducible => "unproducible",
        MissingReason::OutsideBeam(Absence::Width { .. }) => "cut by beam width",
        MissingReason::OutsideBeam(Absence::ChordHypotheses { .. }) => "pruned by chord-hypothesis limit",
        MissingReason::OutsideBeam(Absence::CutAtProposal) => "cut at proposal",
        MissingReason::OutsideBeam(Absence::NeverHeld) => "never held",
    };
    reason.into()
}

/// Whether the reading held at the moment has the analyst's chord, the first-ranked reading's, or another.
pub fn now_inversion(now: Option<&Label>, expert: &Label, engine: &Label) -> String {
    let same =
        |a: &Label, b: &Label| a.root == b.root && a.quality == b.quality && a.inversion == b.inversion;
    let class = match now {
        Some(n) if same(n, expert) => "now has expert's chord",
        Some(n) if same(n, engine) => "now has engine's chord",
        _ => "now has another chord",
    };
    class.into()
}
