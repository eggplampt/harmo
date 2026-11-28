//! The judgments of the cadence detector, each with its sources.
//!
//! These rules read the key layer's hypotheses after the search and add nothing to any score.

use crate::engine::rule::Citation;
use crate::rules::sources::{CAPLIN_2024, KOSTKA_PAYNE_ALMEN_2023};

/// A judgment of the cadence detector, documented with its sources.
pub struct CadenceRule {
    pub id: &'static str,
    pub summary: &'static str,
    pub citations: &'static [Citation],
}

pub const CADENTIAL_DOMINANT: CadenceRule = CadenceRule {
    id: "cadence.cadential_dominant",
    summary: "An authentic or deceptive cadence needs a penultimate dominant: a major triad or dominant \
              seventh chord on the fifth degree of the key, in root position and not heard as an applied \
              chord. An inverted dominant gives a prolongation, not a cadence.",
    citations: &[
        Citation {
            source: CAPLIN_2024,
            locator: "p. 23 (the root-position dominant is the linchpin of the cadential progression; an inverted penultimate dominant projects no cadence)",
        },
        Citation {
            source: CAPLIN_2024,
            locator: "p. 31 (genuine cadences must engage a root-position dominant)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 145 (the PAC is V–I or V7–I with both chords in root position)",
        },
    ],
};

pub const AUTHENTIC_ARRIVAL: CadenceRule = CadenceRule {
    id: "cadence.authentic_arrival",
    summary: "A cadential dominant that moves to the tonic triad of its key in root position makes an \
              authentic cadence, which arrives where the tonic first sounds and confirms that key.",
    citations: &[
        Citation {
            source: CAPLIN_2024,
            locator: "p. 31 (the cadential arrival is where the final harmony of the cadential progression first appears)",
        },
        Citation {
            source: CAPLIN_2024,
            locator: "p. 60 (the final tonic of an authentic cadence is a consonant triad in root position)",
        },
        Citation { source: CAPLIN_2024, locator: "p. 23 (a cadential progression confirms a tonal center)" },
    ],
};

pub const MELODIC_CLOSURE: CadenceRule = CadenceRule {
    id: "cadence.melodic_closure",
    summary: "An authentic cadence is perfect when the highest note sounding as the tonic arrives is the \
              tonic degree, and imperfect otherwise. The first pitch of the upper voice over the final \
              harmony decides.",
    citations: &[
        Citation { source: CAPLIN_2024, locator: "p. 56 (the PAC is complete when the soprano reaches 1̂)" },
        Citation {
            source: CAPLIN_2024,
            locator: "p. 82 (the IAC fails to conclude on the tonic degree in the soprano)",
        },
        Citation {
            source: CAPLIN_2024,
            locator: "p. 31, n. 100 (Koch: the first pitch in the soprano when the final harmony arrives is decisive)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "pp. 145–146 (PAC with 1̂ in the melody; root-position IAC with 3̂ or 5̂)",
        },
    ],
};

pub const DECEPTIVE_ARRIVAL: CadenceRule = CadenceRule {
    id: "cadence.deceptive_arrival",
    summary: "A cadential dominant that moves to the triad on the sixth degree of its key, in root \
              position, in place of the tonic makes a deceptive cadence.",
    citations: &[
        Citation {
            source: CAPLIN_2024,
            locator: "p. 60 (in a deceptive cadential progression the final tonic is replaced, most typically by the submediant)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 147 (a deceptive cadence is V–? where V–I is expected, usually a submediant triad)",
        },
    ],
};

pub const PROLONGED_TONIC: CadenceRule = CadenceRule {
    id: "cadence.prolonged_tonic",
    summary: "A cadential dominant that follows the root-position tonic triad of its key is a neighboring \
              chord within a prolonged tonic, not part of a cadence, so I–V–I with both tonics in root \
              position makes no cadence. A cadential progression usually opens with the tonic in first \
              inversion, or with a pre-dominant.",
    citations: &[
        Citation {
            source: CAPLIN_2024,
            locator: "p. 24 (I–V–I may be an incomplete cadential progression or a prolongation, with the root-position dominant as a neighboring harmony to the prolonged tonic)",
        },
        Citation {
            source: CAPLIN_2024,
            locator: "p. 23 (the initial cadential tonic usually appears in first inversion; a root-position tonic is normally prolonged from the beginning of a thematic unit)",
        },
    ],
};

pub const HALF_ARRIVAL: CadenceRule = CadenceRule {
    id: "cadence.half_arrival",
    summary: "A major triad on the fifth degree of the key, in root position and not heard as an applied \
              chord, makes a half cadence unless, within what the listener has heard ahead, it resolves to \
              the tonic or the submediant of the key in root position or gains a seventh. A dominant that \
              resolves is penultimate, not final, and one that gains a seventh is a dominant arrival rather \
              than a half cadence.",
    citations: &[
        Citation {
            source: CAPLIN_2024,
            locator: "p. 102 (the dominant of a half cadence is a root-position consonant triad, heard as the final event of a group; the penultimate dominant of an authentic cadence typically has a seventh)",
        },
        Citation {
            source: CAPLIN_2024,
            locator: "p. 187 (a half-cadential dominant rendered unstable by an added seventh gives a dominant arrival)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 147 (the half cadence ends with a V chord)",
        },
    ],
};

pub const ARRIVAL_METER: CadenceRule = CadenceRule {
    id: "cadence.arrival_meter",
    summary: "The final chord of a cadence falls on a strong beat (a downbeat, or the middle of a bar in \
              duple meter) or on a stronger beat than the chord before it. A cadential six-four and the \
              dominant it delays count as one chord, from the six-four's onset.",
    citations: &[
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 149 (the last chord of a cadence usually falls on a stronger beat than the chord before it)",
        },
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 135 (the cadential I64 delays the V and falls on a stronger beat)",
        },
    ],
};

pub const GOAL_OF_PASSAGE: CadenceRule = CadenceRule {
    id: "cadence.goal_of_passage",
    summary: "A cadence is the goal of a passage of some length, so none is heard in the first two bars \
              of a piece or within two bars of the last cadence heard. Dominant–tonic progressions that \
              follow a cadence at once prolong its tonic as codettas.",
    citations: &[
        Citation {
            source: KOSTKA_PAYNE_ALMEN_2023,
            locator: "p. 147 (not every V–I is a cadence: only when the I is the goal of a longer passage, usually at least a few measures)",
        },
        Citation {
            source: CAPLIN_2024,
            locator: "p. 38 (after an authentic cadence, codettas prolong its tonic)",
        },
    ],
};

/// The detector's rules, in the order it applies them.
pub const CADENCE_RULES: &[CadenceRule] = &[
    CADENTIAL_DOMINANT,
    PROLONGED_TONIC,
    AUTHENTIC_ARRIVAL,
    MELODIC_CLOSURE,
    DECEPTIVE_ARRIVAL,
    HALF_ARRIVAL,
    ARRIVAL_METER,
    GOAL_OF_PASSAGE,
];
