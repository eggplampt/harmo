//! The pedal parameters that both fit rules read, each at its own place among its rule's parameters.

use crate::engine::rule::Param;

/// The share of a pedal note's evidence set aside for a chord that leaves it out.
pub(super) const PEDAL_DISCOUNT: Param = Param {
    index: 8,
    name: "pedal_discount",
    default: 0.0,
    unit: "ratio",
    provenance: "measured: r28-pedal, round 28 (Kostka, Payne and Almén 2023, p. 210: a pedal point becomes a nonchord tone as the harmonies above it change; with both switches on, 1 / 0.5: tune full -0.07 / +0.01, chord -0.05 / +0.02, neither interval excluding zero above it, against runs/round28/base3.json; 0, off, kept)",
};
/// Whether a held bass is heard as a pedal only where it began as a member of the first chord over it (1) or always (0).
pub(super) const PEDAL_FROM_CHORD_TONE: Param = Param {
    index: 9,
    name: "pedal_from_chord_tone",
    default: 1.0,
    unit: "switch",
    provenance: "chosen: r28-pedal, round 28 (Kostka, Payne and Almén 2023, p. 210: a pedal point begins as a chord tone)",
};
/// Whether a held bass that completes the chord above it as its root is heard as that root rather than as a pedal.
pub(super) const PEDAL_ROOT_TEST: Param = Param {
    index: 10,
    name: "pedal_root_test",
    default: 1.0,
    unit: "switch",
    provenance: "chosen: r28-pedal, round 28 (Kostka, Payne and Almén 2023, p. 210: a pedal point becomes a nonchord tone; a held root under its chord's upper notes does not)",
};
pub(super) const PEDAL: [Param; 3] = [PEDAL_DISCOUNT, PEDAL_FROM_CHORD_TONE, PEDAL_ROOT_TEST];
pub(super) const DISSONANCE_PEDAL_DISCOUNT: Param = Param { index: 5, ..PEDAL_DISCOUNT };
pub(super) const DISSONANCE_PEDAL_FROM_CHORD_TONE: Param = Param { index: 6, ..PEDAL_FROM_CHORD_TONE };
pub(super) const DISSONANCE_PEDAL_ROOT_TEST: Param = Param { index: 7, ..PEDAL_ROOT_TEST };
pub(super) const DISSONANCE_PEDAL: [Param; 3] =
    [DISSONANCE_PEDAL_DISCOUNT, DISSONANCE_PEDAL_FROM_CHORD_TONE, DISSONANCE_PEDAL_ROOT_TEST];
