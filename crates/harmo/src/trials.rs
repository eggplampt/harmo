//! Trial settings that each put back the alternative to one decision of docs/design/listener-state.md, or try a
//! proposed revision of one, so that the decision can be judged against it by a blind sample. All are off by
//! default. An analysis keeps them in its layers (`Layers::trials`), from which its rules and memories read them.

/// The alternative to a decision, as a bit of `Config::listener_alternatives`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Alternative {
    /// Decision 9: the chord before stays held through another chord the notes state wherever that chord shares
    /// two notes with it.
    ChangeShared = 1,
    /// Decision 10: a note whose leaving fits no kind rules no chord out.
    NoKindRulesNothing = 2,
    /// Decision 10: the test by figure's grounds that the design names none for rule a chord out as well: a
    /// note outside the chord that follows another within its segment, and a chord the notes leave without
    /// support.
    FigureGrounds = 4,
    /// Decision 11: the leading-tone triad stated over the dominant is another chord.
    DominantChange = 8,
    /// Decision 13: where the notes state no chord, a new chord enters only where the notes over the next two
    /// quarter notes fit it better than the chord before.
    ImpliedBefore = 16,
    /// Decision 14: a tonic six-four is cadential only on a stronger beat, or a stronger part of the beat, than
    /// the dominant it resolves to.
    SixFourMetre = 32,
    /// Decision 4: before any key is held, the first chord brings in the keys it is the tonic or dominant of,
    /// in place of the keys whose scale holds the notes.
    OpeningTonicDominant = 64,
    /// Decision 5: a chord is named in the key in play beside the key held, as a modulation, only where a sign
    /// of that key brings it in for the history, as for a key out of play.
    LocalNeedsSign = 128,
    /// Decision 7: a cadence that confirms the key in play leaves the key before held until the key in play's
    /// span ends.
    KeepKeyBefore = 256,
    /// Decision 8: the relative major of a minor key enters at the signs of any other key, its notes foreign to
    /// the key held not required: a tonic six-four resolving to its dominant, its dominant, or its tonic at the
    /// start of a phrase.
    RelativeAnySign = 512,
    /// Decision 15: a cadence in the key in play confirms it at its arrival.
    ConfirmAtArrival = 1024,
    /// Decision 15: the onset after a fermata begins a group only where the gap rule finds one.
    FermataNoGap = 2048,
    /// Decision 17: a local tonic brought in by an applied chord stays in play, as any key in play does, until the
    /// music goes on in the key held, in place of lapsing once the chord after the applied chord has passed.
    LocalUntilReturn = 4096,
    /// Decision 17: a key's tonic after its dominant brings the key into play wherever the dominant's root is the
    /// tonic of neither key in play, the dominant diatonic in the key held or not.
    DiatonicDominantSign = 8192,
    /// The chord that ends a local tonic's span, the music going on in the key held, may still be named in the
    /// local tonic, as a key in play before it.
    NameInKeyEnded = 16384,
    /// The dominant awaited keeps its quality and whether it is a major triad, as the chord before was heard.
    AwaitedWhole = 32768,
    /// Decision 18: the local tonic a tonic six-four brings in stays in play until the music goes on in the key held,
    /// a cadence in it, or a sign of a third key, as before decision 18.
    SixFourLasts = 65536,
    /// Decision 17, proposed revision ("The dominant key over the home key"): the dominant's key, brought in by an
    /// applied chord, stays in play while the last form of the key held's fourth degree heard is the raised one,
    /// and an applied chord to its own dominant keeps it in play.
    DominantKeyStays = 131072,
    /// Decision 4, proposed revision ("The key of the first chord"): where the first chord is the tonic triad of the
    /// opening reading's key, that reading is held beside the other opening readings as a key held: no note outside
    /// its scale rules it out, and a sign that settles another opening reading leaves it held, the other key coming
    /// in beside it as a local tonic.
    FirstChordKey = 262144,
}

/// The trial settings that an analysis runs with, which the layers carry so that every rule, memory and reader of
/// that analysis reads the same ones.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Trials {
    /// The alternatives switched on, one bit for each (`Config::listener_alternatives`).
    pub alternatives: u32,
    /// Whether hypotheses whose listener states differ only in their local tonic are held as one
    /// (`Config::listener_key_set`, read only in the search that holds a listener state).
    pub key_set: bool,
}

impl Trials {
    /// No alternative switched on.
    pub const NONE: Trials = Trials { alternatives: 0, key_set: false };

    /// Reports whether an alternative is switched on.
    /// Returns the trial settings of a search's configuration.
    pub fn of(config: &crate::engine::search::Config) -> Trials {
        Trials {
            alternatives: config.listener_alternatives,
            key_set: config.listener_state && config.listener_key_set,
        }
    }

    pub fn has(self, alternative: Alternative) -> bool {
        self.alternatives & alternative as u32 != 0
    }
}
