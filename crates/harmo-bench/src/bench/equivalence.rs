//! The equivalences: the conventions by which a label that is not the expert's says the same thing, so that it is
//! written differently, one of the four practical verdicts.
//!
//! Each equivalence is applied against the expert's label as given,
//! without chaining one onto another,
//! except that the timing tolerance also applies the other equivalences to nearby frames.
//!
//! This is the full list of what counts as written differently; `Credit` describes each equivalence
//! and the `equivalence_*` modules hold their conditions.
//! Genuinely different readings never count: a pedal or passing six-four read as the chord around it,
//! a leading-tone seventh chord read as V7 outside the expert's own succession of the two,
//! an applied chord read from another key, relative or parallel keys,
//! a tonicized area read as a modulation beyond the chords `Tonicization` allows,
//! a change of key written at a chord that belongs to only one of the keys, or roots a third apart.

pub(crate) mod bass;
pub mod detail;
pub(crate) mod pedal;
pub mod pivot;
pub(crate) mod six_four;

use crate::differences::key::split::is_identical_chord;
use bass::{SILENT, TwoBasses};
use detail::{Embellishment, JudgedReading, embellishments, is_supported};
use harmo::pitch::pitch_class;
use harmo::score::frames::LabelRuns;
use harmo::score::slicing::Slice;
use harmo::theory::key::Key;
use harmo::theory::label::Label;
use harmo::theory::label::equivalence::{
    is_applied_in_other_key, is_dominant_and_leading_tone_chord, is_leading_tone_chord_of_either_mode,
    is_rootless_dominant, is_same_but_inversion, is_tonicized_chord_in_its_key, is_triad_and_its_seventh,
};
use harmo::theory::label::matching::is_exact_match;
use harmo::tonicization::tonicized_keys::{
    brief_area_homes, entered_areas, is_same_chord_in, tonicized_keys,
};
use pedal::{Pedal, find_pedals};
use pivot::{KeyChanges, shared_change};
use serde::Serialize;
use six_four::{cadential_resolutions, is_dominant_of, is_over_dominant};

/// How a frame's label came to match, the equivalences in the order they are tried.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize)]
pub enum Credit {
    Exact,
    /// The expert labels a triad and then its seventh chord, or the reverse,
    /// and the engine gives either label anywhere in the pair;
    /// or the chord's seventh sounds in only part of one expert label,
    /// and the engine gives the triad or the seventh chord anywhere in it.
    /// A seventh that occupies only part of a chord may be labeled as a seventh
    /// or as a nonchord tone (Kostka, Payne and Almén 2023, pp. 219, 247).
    Seventh,
    /// The expert relabels one chord with another inversion as its bass moves, such as I6 then I,
    /// and the engine gives either label anywhere over the pair. The two labels name the same chord.
    Inversion,
    /// An applied chord X/Y against X in the key that Y stands for (Kostka, Payne and Almén 2023,
    /// ch. 16, on tonicization against modulation),
    /// or a leading-tone chord applied to the same root in the other mode, such as viio7/V against viio7/v
    /// (p. 297),
    /// or, after a dominant or leading-tone chord applied to a key, that key's tonic triad written relative to it
    /// against the same chord as a diatonic chord of the main key, such as V7/V then I/V against V in C
    /// (pp. 256, 288–289: the chord a secondary function tonicizes keeps its own numeral in the key);
    /// not its six-four, nor a chord with a note outside the main key,
    /// nor another chord of the tonicized key, such as IV/V against I, which says what the chord does there.
    Applied,
    /// A chord that one reading writes relative to a key it tonicizes without leaving its own key,
    /// applied to that key or as its tonic reached by an authentic cadential progression,
    /// against the same chord in that key read as a short modulation;
    /// or the reverse, unless the modulation is confirmed by a cadence followed by more music in the new key.
    /// The line between tonicization and modulation is not clearly drawn
    /// (Kostka, Payne and Almén 2023, pp. 298–299; Caplin, *Cadence*, pp. 121–122, 588, 591).
    Tonicization,
    /// The same change of key written at different chords: one reading names a chord in the new key
    /// where the other still names it in the old one, and every chord between the two changes
    /// is diatonic to both keys, so that either could be the pivot
    /// (Kostka, Payne and Almén 2023, pp. 302–304; Burstein and Straus 2016, pp. 371, 384).
    /// The two changes lie at most `--pivot-limit` quarter notes apart (8 by default, measured on `tune`:
    /// between experts the credit stops growing there).
    Pivot,
    /// A dominant seventh without its root against the leading-tone chord (Burstein
    /// and Straus 2016, ch. 13; Kostka, Payne and Almén 2023, ch. 7).
    Rootless,
    /// Over a pedal, the chord above it regardless of inversion,
    /// or the chord the bass belongs to; over any held bass,
    /// the expert's root-position chord named over that bass (Kostka, Payne and Almén 2023, ch. 13).
    Pedal,
    /// The same chord with another bass, where one label takes the lowest sounding chord tone
    /// and the other the chord tone struck at the chord's onset
    /// (Kostka, Payne and Almén 2023, p. 134).
    Bass,
    /// The same chord in root position and with its third in the bass, where the lowest note moves between the
    /// root and the third under the expert's label, each the lowest for an eighth note or more,
    /// and the bass the label names is the lowest note within a quarter note of the moment,
    /// counting only moments where another note sounds above it, so that a line alone is not a bass:
    /// the bass arpeggiates the chord, and either note may be taken as its primary bass
    /// (Kostka, Payne and Almén 2023, pp. 115, 134).
    Arpeggio,
    /// A brief chord between two statements of another, labelled by one reading
    /// and left inside the chord it embellishes by the other (Burstein and Straus 2016, p. 331).
    /// A brief chord lasts at most `--detail-limit` quarter notes (one by default, measured on `tune`:
    /// beyond it the brief chords credited begin to fill whole bars).
    Detail,
    /// A cadential six-four, over the dominant in the bass and resolving to the dominant over the same bass,
    /// labelled as the tonic six-four by one reading and as the dominant by the other
    /// (Kostka, Payne and Almén 2023, p. 135; Caplin, Cadence, pp. 23, 59).
    SixFour,
    /// The expert labels the dominant (V or V7) and then a leading-tone chord (viio, viio7 or viiø7)
    /// of the same key and tonicization, or the reverse,
    /// and the engine gives either label anywhere over the pair.
    /// The two spell one dominant function (Kostka, Payne and Almén 2023, p. 102).
    Dominant,
    /// The expert's label, or an equivalent of it, a little earlier or later.
    /// No source gives the tolerance; it is a measurement convention, `--timing-tolerance` quarter notes
    /// (an eighth note by default, measured on `tune`: beyond it each further frame of reach credits less).
    Timing,
}

/// The equivalences that credit a frame the exact measure does not, in the order they are tried.
pub const EQUIVALENCES: [Credit; 13] = [
    Credit::Seventh,
    Credit::Inversion,
    Credit::Applied,
    Credit::Tonicization,
    Credit::Pivot,
    Credit::Rootless,
    Credit::Pedal,
    Credit::Bass,
    Credit::Arpeggio,
    Credit::Detail,
    Credit::SixFour,
    Credit::Dominant,
    Credit::Timing,
];

/// The equivalences whose share of the analysts' own disagreement is reported:
/// how much detail they label, which note they take as the bass,
/// whether they write a cadential six-four as the tonic six-four or as the dominant,
/// whether they write one dominant in succession as V and as a leading-tone chord,
/// whether they hear a passage as a tonicization or as a short modulation,
/// and at which common chord they write a change of key.
pub const EXPLAINED_EQUIVALENCES: [Credit; 6] =
    [Credit::Bass, Credit::Detail, Credit::SixFour, Credit::Dominant, Credit::Tonicization, Credit::Pivot];

impl Credit {
    pub fn name(self) -> &'static str {
        match self {
            Credit::Exact => "exact",
            Credit::Seventh => "seventh",
            Credit::Inversion => "inversion",
            Credit::Applied => "applied",
            Credit::Tonicization => "tonicization",
            Credit::Pivot => "pivot",
            Credit::Rootless => "rootless",
            Credit::Pedal => "pedal",
            Credit::Bass => "bass",
            Credit::Arpeggio => "arpeggio",
            Credit::Detail => "detail",
            Credit::SixFour => "six-four",
            Credit::Dominant => "dominant",
            Credit::Timing => "timing",
        }
    }

    /// Returns the equivalence with the given name.
    pub fn named(name: &str) -> Option<Credit> {
        EQUIVALENCES.into_iter().find(|e| e.name() == name)
    }
}

/// A set of equivalences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Equivalences(u16);

impl Equivalences {
    pub const ALL: Equivalences = Equivalences(u16::MAX);

    pub fn contains(self, credit: Credit) -> bool {
        self.0 & bit(credit) != 0
    }

    pub fn without(self, credit: Credit) -> Equivalences {
        Equivalences(self.0 & !bit(credit))
    }

    pub fn with(self, credit: Credit) -> Equivalences {
        Equivalences(self.0 | bit(credit))
    }
}

fn bit(credit: Credit) -> u16 {
    1 << credit as u16
}

/// How the equivalences judge a label, in frames.
#[derive(Clone, Copy, Debug)]
pub struct Judging {
    /// How many frames away the timing tolerance looks.
    pub reach: usize,
    /// The most frames that a brief chord may last under the level-of-detail equivalence.
    pub detail_frames: usize,
    /// The most frames that may lie between two readings' changes of key under the pivot equivalence.
    pub pivot_frames: usize,
    /// The equivalences applied.
    pub equivalences: Equivalences,
    /// Whether the inversion equivalence credits a label only where the bass it names is the lowest note
    /// sounding at the moment, since a chord's inversion is named by the bass that sounds
    /// (Kostka, Payne and Almén 2023, p. 134). The verdicts ask it.
    pub inversion_heard: bool,
}

/// What sounds at each frame of a piece.
pub struct FrameSounds {
    /// The pitch classes sounding, one bit each.
    pub sounding: Vec<u16>,
    /// The pitch class of the lowest note sounding.
    pub lowest: Vec<Option<u8>>,
    /// For each pitch class, the lowest MIDI pitch sounding in it, or `SILENT`.
    pub lowest_midi: Vec<[u8; 12]>,
}

impl FrameSounds {
    /// Reads the sounds at each frame from the slice sounding there.
    pub fn new(slices: &[Slice], frame_slices: &[usize]) -> FrameSounds {
        let sounding_in =
            |slice: &Slice| slice.notes.iter().fold(0, |mask, n| mask | 1 << pitch_class(n.tpc));
        let at = |&slice: &usize| slices.get(slice);
        FrameSounds {
            sounding: frame_slices.iter().map(|s| at(s).map_or(0, sounding_in)).collect(),
            lowest: frame_slices
                .iter()
                .map(|s| at(s).and_then(Slice::bass).map(|n| pitch_class(n.tpc)))
                .collect(),
            lowest_midi: frame_slices.iter().map(|s| at(s).map_or([SILENT; 12], lowest_midi)).collect(),
        }
    }
}

/// Returns, for each pitch class, the lowest MIDI pitch of the slice sounding in it.
fn lowest_midi(slice: &Slice) -> [u8; 12] {
    let mut lowest = [SILENT; 12];
    for note in slice.notes.iter().rev() {
        lowest[pitch_class(note.tpc) as usize] = note.midi.clamp(0, 127) as u8;
    }
    lowest
}

/// What one expert analysis implies about equivalent labels, worked out once per piece.
pub struct ExpertEquivalents {
    /// The runs of equal labels.
    runs: LabelRuns,
    /// For each run, the labels of the neighboring runs that pair with it as a triad and its seventh.
    partners: Vec<[Option<Label>; 2]>,
    /// For each run, the labels of the neighboring runs that name the same chord in another inversion.
    inversions: Vec<[Option<Label>; 2]>,
    /// For each run, the labels of the neighboring runs that spell the same dominant from its other side.
    dominants: Vec<[Option<Label>; 2]>,
    /// For each run, the pitch classes that sound somewhere in it and those that sound throughout.
    run_sounds: Vec<RunSounds>,
    /// For each frame, the index into `pedals` of the pedal it lies over, if any.
    pedal_of: Vec<u32>,
    pedals: Vec<Pedal>,
    /// For each run, its struck and lowest chord tones, where they differ.
    basses: Vec<Option<TwoBasses>>,
    /// For each run, the pitch classes that sound as its lowest note under another note for an eighth note or
    /// more, one bit each.
    lowest_notes: Vec<u16>,
    /// For each run, the chords around it, where it embellishes the chord they state.
    embellishments: Vec<Option<Embellishment>>,
    /// For each run, the frame where it resolves to the dominant, where it is a cadential six-four.
    resolutions: Vec<Option<usize>>,
    /// For each run, the key it is written relative to while the analysis stays in its own key.
    tonicized: Vec<Option<Key>>,
    /// For each run, whether it is a chord of a tonicized key that a chord leading into that key led into.
    entered: Vec<bool>,
    /// For each frame, the key around it where it lies in a brief, unconfirmed key area.
    brief_homes: Vec<Option<Key>>,
    key_changes: KeyChanges,
}

impl ExpertEquivalents {
    pub fn new(labels: &[Option<Label>], sounds: &FrameSounds) -> ExpertEquivalents {
        let runs = LabelRuns::new(labels);
        let (pedal_of, pedals) = find_pedals(labels, &sounds.lowest);
        let two_basses =
            |&(start, end): &(usize, usize)| TwoBasses::new(&labels[start]?, &sounds.lowest_midi[start..end]);
        ExpertEquivalents {
            partners: neighbor_partners(labels, &runs.spans, is_triad_and_its_seventh),
            inversions: neighbor_partners(labels, &runs.spans, is_same_but_inversion),
            dominants: neighbor_partners(labels, &runs.spans, is_dominant_and_leading_tone_chord),
            run_sounds: runs
                .spans
                .iter()
                .map(|&(start, end)| RunSounds::new(&sounds.sounding[start..end]))
                .collect(),
            pedal_of,
            pedals,
            basses: runs.spans.iter().map(two_basses).collect(),
            lowest_notes: runs.spans.iter().map(|&(start, end)| lowest_notes(sounds, start..end)).collect(),
            embellishments: embellishments(labels, &runs),
            resolutions: cadential_resolutions(labels, &runs),
            tonicized: tonicized_keys(labels, &runs),
            entered: entered_areas(labels, &runs),
            brief_homes: brief_area_homes(labels),
            key_changes: KeyChanges::new(labels),
            runs,
        }
    }
}

/// One expert analysis of a piece with what is needed to judge equivalent labels against it.
pub struct ExpertView<'a> {
    pub labels: &'a [Option<Label>],
    pub equivalents: &'a ExpertEquivalents,
    pub sounds: &'a FrameSounds,
    pub judging: Judging,
}

impl ExpertView<'_> {
    /// Returns how the label matches the expert's at the frame, or `None` if it does not.
    pub fn credit(&self, label: &Label, frame: usize) -> Option<Credit> {
        let truth = self.labels.get(frame).copied().flatten()?;
        if is_exact_match(label, &truth) {
            return Some(Credit::Exact);
        }
        if let Some(credit) = self.equivalent_at(label, frame, frame) {
            return Some(credit);
        }
        if !self.applies(Credit::Timing) {
            return None;
        }
        let reach = self.judging.reach;
        let nearby = frame.saturating_sub(reach)..(frame + reach + 1).min(self.labels.len());
        let matches = |&near: &usize| {
            self.labels[near].is_some_and(|t| is_exact_match(label, &t))
                || self.equivalent_at(label, near, frame).is_some()
        };
        nearby.filter(|&near| near != frame).any(|near| matches(&near)).then_some(Credit::Timing)
    }

    /// Returns how the reading's label at the frame matches the expert's there, or `None` if it does not.
    /// Besides what `credit` accepts, the reading may label a brief chord
    /// that the expert leaves inside the chord it embellishes.
    pub fn credit_in(&self, reading: &JudgedReading, frame: usize) -> Option<Credit> {
        let label = reading.labels.get(frame).copied().flatten()?;
        let credit = self.credit(&label, frame);
        credit
            .or_else(|| self.is_finer_detail(reading, frame).then_some(Credit::Detail))
            .or_else(|| self.is_cadential_six_four(reading, frame).then_some(Credit::SixFour))
            .or_else(|| self.is_tonicized_brief_area(reading, frame, true).then_some(Credit::Tonicization))
            .or_else(|| self.is_pivot_placement(reading, frame).then_some(Credit::Pivot))
    }

    /// Reports whether the reading names the expert's chord at the frame in the other key of a change of key
    /// that both make nearby, with only chords common to both keys between the two changes.
    fn is_pivot_placement(&self, reading: &JudgedReading, frame: usize) -> bool {
        let (Some(label), Some(truth)) = (reading.labels[frame], self.labels[frame]) else {
            return false;
        };
        let is_near_common_run = || {
            let gap = shared_change(&self.equivalents.key_changes, reading.key_changes(), frame);
            gap.is_some_and(|g| {
                g.frames() <= self.judging.pivot_frames && g.is_common_run([self.labels, reading.labels])
            })
        };
        self.applies(Credit::Pivot)
            && label.key != truth.key
            && is_identical_chord(&label, &truth)
            && is_near_common_run()
    }

    /// Reports whether the reading's key at the frame counts as the expert's under the equivalences:
    /// it is the same key, or an equivalence credits the frame, or the two keys are those of a tonicization
    /// and a short modulation that the tonicization equivalence allows, whatever chords they name.
    pub fn is_key_credited_in(&self, reading: &JudgedReading, frame: usize) -> bool {
        let (Some(label), Some(truth)) = (reading.labels[frame], self.labels[frame]) else {
            return false;
        };
        let run = self.equivalents.runs.of[frame] as usize;
        let tonicizes =
            self.applies(Credit::Tonicization) && self.equivalents.tonicized[run] == Some(label.key);
        label.key == truth.key
            || tonicizes
            || self.is_tonicized_brief_area(reading, frame, false)
            || self.credit_in(reading, frame).is_some()
    }

    /// Reports whether the expert's label at the frame lies in a brief key area that the expert does not
    /// confirm by a cadence, and the reading stays in the key around it, writing its label at the frame
    /// relative to the expert's key, naming the expert's chord if `same_chord`.
    fn is_tonicized_brief_area(&self, reading: &JudgedReading, frame: usize, same_chord: bool) -> bool {
        let (Some(label), Some(truth)) = (reading.labels[frame], self.labels[frame]) else {
            return false;
        };
        let is_named = |key: Key| !same_chord || is_same_chord_in(&truth, key, &label);
        self.applies(Credit::Tonicization)
            && self.equivalents.brief_homes[frame] == Some(label.key)
            && reading.tonicized_at(frame) == Some(truth.key)
            && is_named(truth.key)
    }

    /// Reports whether the reading labels a cadential six-four at the frame
    /// where the expert labels the dominant it resolves to, both at the frame and at the resolution.
    fn is_cadential_six_four(&self, reading: &JudgedReading, frame: usize) -> bool {
        let (Some(six_four), Some(resolution)) =
            (reading.labels[frame], reading.cadential_resolution_at(frame))
        else {
            return false;
        };
        let is_dominant =
            |at: usize| self.labels.get(at).copied().flatten().is_some_and(|l| is_dominant_of(&l, &six_four));
        self.applies(Credit::SixFour)
            && is_dominant(frame)
            && is_dominant(resolution)
            && is_over_dominant(&six_four, &self.sounds.lowest, frame, resolution)
    }

    /// Reports whether the reading labels a brief chord at the frame
    /// that lies inside the expert's label of the chord it embellishes,
    /// where the notes belong to the brief chord at least as much as to the expert's.
    fn is_finer_detail(&self, reading: &JudgedReading, frame: usize) -> bool {
        let found = reading.embellishment_at(frame, self.judging.detail_frames);
        let Some(Embellishment { start, end, inner, around: [before, _] }) = found else {
            return false;
        };
        let states = |at: usize| {
            self.labels.get(at).copied().flatten().is_some_and(|l| is_same_but_inversion(&l, &before))
        };
        self.applies(Credit::Detail)
            && [frame, start - 1, end].into_iter().all(states)
            && is_supported(&inner, &before, &self.sounds.sounding[start..end])
    }

    /// Reports whether the pitch class is the lowest note sounding, under another pitch class, at some frame
    /// within a quarter note of `frame`.
    fn is_lowest_near(&self, pitch_class: u8, frame: usize) -> bool {
        let lowest = &self.sounds.lowest;
        let mut near = frame.saturating_sub(QUARTER_FRAMES)..(frame + QUARTER_FRAMES + 1).min(lowest.len());
        near.any(|at| lowest[at] == Some(pitch_class) && is_under_another(self.sounds, at))
    }

    fn applies(&self, credit: Credit) -> bool {
        self.judging.equivalences.contains(credit)
    }

    /// Returns the equivalence, other than timing,
    /// between the label and the expert's label at frame `expert`,
    /// judging what sounds from frame `heard`.
    fn equivalent_at(&self, label: &Label, expert: usize, heard: usize) -> Option<Credit> {
        let truth = self.labels[expert]?;
        let equivalents = self.equivalents;
        let run = equivalents.runs.of[expert] as usize;
        let is_partner =
            |partners: &[Option<Label>; 2]| partners.iter().flatten().any(|p| is_exact_match(label, p));
        let has_partial_seventh = || {
            let sounds = &equivalents.run_sounds[run];
            is_triad_and_its_seventh(label, &truth)
                && seventh_of(label, &truth).is_some_and(|pc| sounds.is_partial(pc))
        };
        let pedal = || equivalents.pedals.get(equivalents.pedal_of[expert] as usize);
        let embellishment =
            || equivalents.embellishments[run].filter(|e| e.end - e.start <= self.judging.detail_frames);
        let is_cadential = || {
            let resolution = equivalents.resolutions[run];
            resolution.is_some_and(|r| {
                is_dominant_of(label, &truth) && is_over_dominant(&truth, &self.sounds.lowest, heard, r)
            })
        };
        let tonicizes = || equivalents.tonicized[run].is_some_and(|key| is_same_chord_in(label, key, &truth));
        let tests: [(Credit, &dyn Fn() -> bool); 11] = [
            (Credit::Seventh, &|| is_partner(&equivalents.partners[run]) || has_partial_seventh()),
            (Credit::Inversion, &|| {
                is_partner(&equivalents.inversions[run])
                    && (!self.judging.inversion_heard
                        || self.sounds.lowest[heard] == Some(pitch_class(label.bass())))
            }),
            (Credit::Applied, &|| {
                is_applied_in_other_key(label, &truth)
                    || is_leading_tone_chord_of_either_mode(label, &truth)
                    || (equivalents.entered[run] && is_tonicized_chord_in_its_key(label, &truth))
            }),
            (Credit::Tonicization, &tonicizes),
            (Credit::Rootless, &|| is_rootless_dominant(label, &truth, self.sounds.sounding[heard])),
            (Credit::Pedal, &|| pedal().is_some_and(|p| p.credits(label, &truth))),
            (Credit::Bass, &|| equivalents.basses[run].is_some_and(|b| b.credits(label, &truth))),
            (Credit::Arpeggio, &|| {
                is_arpeggiated_bass(label, &truth, equivalents.lowest_notes[run])
                    && self.is_lowest_near(pitch_class(label.bass()), heard)
            }),
            (Credit::Detail, &|| {
                embellishment().is_some_and(|e| e.around.iter().any(|a| is_exact_match(label, a)))
            }),
            (Credit::SixFour, &is_cadential),
            (Credit::Dominant, &|| is_partner(&equivalents.dominants[run])),
        ];
        tests.into_iter().find(|&(credit, test)| self.applies(credit) && test()).map(|(credit, _)| credit)
    }
}

/// The pitch classes sounding over a run of frames, one bit each.
struct RunSounds {
    anywhere: u16,
    throughout: u16,
}

impl RunSounds {
    /// Reads the run's sounds, passing over silent frames.
    fn new(sounding: &[u16]) -> RunSounds {
        let heard = sounding.iter().filter(|&&mask| mask != 0);
        RunSounds {
            anywhere: heard.clone().fold(0, |mask, &frame| mask | frame),
            throughout: heard.fold(u16::MAX, |mask, &frame| mask & frame),
        }
    }

    /// Reports whether the pitch class sounds in some of the run's frames but not all of them.
    fn is_partial(&self, pitch_class: u8) -> bool {
        let bit = 1 << pitch_class;
        self.anywhere & bit != 0 && self.throughout & bit == 0
    }
}

/// A quarter note, in frames.
const QUARTER_FRAMES: usize = 8;

/// The fewest frames for which a pitch class must sound as the lowest note under a label to count as one of
/// the notes its bass arpeggiates: an eighth note, so that a passing note in the bass does not count.
const ARPEGGIATED_FRAMES: usize = 4;

/// Returns the pitch classes that sound as the lowest note, under another pitch class, for at least
/// `ARPEGGIATED_FRAMES` of the frames. A line sounding alone is left out: its notes are a melody, not a bass.
fn lowest_notes(sounds: &FrameSounds, frames: std::ops::Range<usize>) -> u16 {
    let mut counts = [0usize; 12];
    for frame in frames.filter(|&frame| is_under_another(sounds, frame)) {
        sounds.lowest[frame].into_iter().for_each(|pc| counts[pc as usize] += 1);
    }
    (0..12).filter(|&pc| counts[pc] >= ARPEGGIATED_FRAMES).fold(0, |mask, pc| mask | 1 << pc)
}

/// Reports whether two or more pitch classes sound at the frame, so that its lowest note lies under another.
fn is_under_another(sounds: &FrameSounds, frame: usize) -> bool {
    sounds.sounding[frame].count_ones() >= 2
}

/// Reports whether the two labels name one chord, one in root position and one with its third in the bass,
/// and both its root and its third sound as the lowest note under the expert's label.
fn is_arpeggiated_bass(label: &Label, truth: &Label, lowest_notes: u16) -> bool {
    let inversions = [label.inversion.min(truth.inversion), label.inversion.max(truth.inversion)];
    let mut members = truth.chord().members().map(pitch_class);
    let (Some(root), Some(third)) = (members.next(), members.next()) else {
        return false;
    };
    let sounds_lowest = |pc: u8| lowest_notes & (1 << pc) != 0;
    inversions == [0, 1] && is_same_but_inversion(label, truth) && sounds_lowest(root) && sounds_lowest(third)
}

/// Returns the pitch class of the seventh of whichever label is a seventh chord.
fn seventh_of(a: &Label, b: &Label) -> Option<u8> {
    let seventh_chord = if a.quality.triad().is_some() { a } else { b };
    seventh_chord.chord().members().nth(3).map(pitch_class)
}

/// Returns, for each run of equal labels, the neighboring runs' labels that pair with it by `pairs`.
fn neighbor_partners(
    labels: &[Option<Label>],
    runs: &[(usize, usize)],
    pairs: fn(&Label, &Label) -> bool,
) -> Vec<[Option<Label>; 2]> {
    let label_of = |run: Option<&(usize, usize)>| run.and_then(|&(start, _)| labels[start]);
    let partner = |own: Option<Label>, other: Option<Label>| {
        other.filter(|o| own.is_some_and(|own| own != *o && pairs(&own, o)))
    };
    let pair = |index: usize| {
        let own = label_of(runs.get(index));
        let before = index.checked_sub(1).and_then(|i| runs.get(i));
        [partner(own, label_of(before)), partner(own, label_of(runs.get(index + 1)))]
    };
    (0..runs.len()).map(pair).collect()
}

#[cfg(test)]
#[path = "equivalence_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "equivalence_tonicization_tests.rs"]
mod tonicization_tests;
