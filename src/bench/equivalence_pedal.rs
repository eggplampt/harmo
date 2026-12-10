//! Finds pedals: a bass note held or restruck while the harmony above it changes.
//!
//! Kostka, Payne and Almén (2023, ch. 13,
//! "The Pedal Point") describe a pedal point as a tone that begins as a chord tone,
//! becomes a nonchord tone as the harmonies around it change, and ends as a chord tone again,
//! and advise leaving the inversions of the chords above it unmarked (p. 210).
//! Their example writes IV, without a figure, over a held tonic (Example 13-9),
//! which ch. 9 writes as the pedal six-four IV64 (pp. 139–140).

use super::equivalence_rules::is_same_but_inversion;
use super::frames::label_runs;
use super::metrics::is_exact_match;
use crate::pitch::pitch_class;
use crate::theory::label::Label;

/// Marks a frame that lies over no pedal.
pub const NO_PEDAL: u32 = u32::MAX;

/// A bass pitch class held or restruck through two or more of the expert's labels.
#[derive(Clone, Copy, Debug)]
pub struct Pedal {
    pub bass: u8,
    /// The expert's labels at the pedal's start and end, where the pedal note is their bass.
    /// Both are `None` over a held bass that every label contains, which is not a pedal point.
    pub chords: [Option<Label>; 2],
    /// Whether some label leaves the held bass out, or the labels are a pedal six-four,
    /// so that the bass is a pedal point and the inversions above it go unmarked.
    pub is_pedal_point: bool,
}

impl Pedal {
    /// Reports whether, over this held bass, the label counts as the expert's:
    /// it is one of the pedal's own chords;
    /// or, over a pedal point, where the expert names the chord above the pedal
    /// as if the pedal were absent, the label names the same chord in any inversion;
    /// or, over any held bass, where the expert writes a chord that contains the bass
    /// in root position without marking the bass, the label names that chord over the held bass.
    pub fn credits(&self, label: &Label, truth: &Label) -> bool {
        let is_above_pedal = pitch_class(truth.bass()) != self.bass;
        let is_unmarked_over_bass = truth.inversion == 0 && pitch_class(label.bass()) == self.bass;
        let is_over_pedal = self.is_pedal_point || is_unmarked_over_bass;
        let is_pedal_chord = self.chords.iter().flatten().any(|c| is_exact_match(label, c));
        // Trial: the reverse, where the expert names the chord in the inversion the pedal makes and the label
        // names it in root position. PEDAL_BOTH=8 credits it over any pedal point; bit 1 needs the pedal to
        // begin as the bass of a chord, bit 2 to end as one, bit 4 needs the expert's chord to be a six-four.
        let mode: u32 = std::env::var("PEDAL_BOTH").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let begins = mode & 1 == 0 || self.chords[0].is_some();
        let ends = mode & 2 == 0 || self.chords[1].is_some();
        let six_four = mode & 4 == 0 || truth.inversion == 2;
        let is_unmarked_above = self.is_pedal_point
            && mode != 0
            && begins
            && ends
            && six_four
            && !is_above_pedal
            && truth.inversion != 0
            && label.inversion == 0;
        is_pedal_chord
            || (is_above_pedal && is_over_pedal || is_unmarked_above) && is_same_but_inversion(label, truth)
    }
}

/// Finds the held basses: spans over which the lowest pitch class stays the same through two
/// or more of the expert's labels.
/// A held bass is a pedal point where at least one of the labels leaves it out,
/// so that the bass becomes a nonchord tone,
/// or where one chord over the bass returns after six-four chords over it, as in I–IV64–I.
/// Returns each frame's index into the pedals, and the pedals.
pub fn find_pedals(labels: &[Option<Label>], lowest: &[Option<u8>]) -> (Vec<u32>, Vec<Pedal>) {
    let mut pedal_of = vec![NO_PEDAL; labels.len()];
    let mut pedals = Vec::new();
    let mut start = 0;
    for frame in 1..=labels.len() {
        if frame < labels.len() && lowest[frame] == lowest[start] {
            continue;
        }
        if let Some(pedal) = lowest[start].and_then(|pc| pedal(&labels[start..frame], pc)) {
            pedal_of[start..frame].fill(pedals.len() as u32);
            pedals.push(pedal);
        }
        start = frame;
    }
    (pedal_of, pedals)
}

/// Returns the held bass over a span with a single lowest pitch class,
/// if the span has two or more labels.
fn pedal(labels: &[Option<Label>], bass: u8) -> Option<Pedal> {
    let chords: Vec<Label> = label_runs(labels).iter().filter_map(|&(start, _)| labels[start]).collect();
    let has_bass = |label: &Label| label.chord().members().any(|m| pitch_class(m) == bass);
    let is_pedal_point = !chords.iter().all(has_bass) || is_six_four_split(&chords, bass);
    let over_bass =
        |label: Option<&Label>| label.copied().filter(|l| is_pedal_point && pitch_class(l.bass()) == bass);
    let pedal_chords = [over_bass(chords.first()), over_bass(chords.last())];
    (chords.len() >= 2).then_some(Pedal { bass, chords: pedal_chords, is_pedal_point })
}

/// Reports whether the labels over a held bass are a root-position chord,
/// then one or more six-four chords over its root, then the first chord again, as in I–(IV64)–I.
/// Kostka, Payne and Almén (2023, ch. 9, pp. 139–140) call such a chord a pedal six-four,
/// which elaborates the chord around it and is written in parentheses. Their other pedal six-four,
/// V–(I64)–V, is left out,
/// because a tonic six-four over the dominant counts against V only as a cadential six-four,
/// which a six-four after V is not.
fn is_six_four_split(chords: &[Label], bass: u8) -> bool {
    let [first, inner @ .., last] = chords else { return false };
    let is_pedal_six_four = |label: &Label| {
        let is_tonic = label.root == label.reference_key().tonic;
        label.inversion == 2 && pitch_class(label.bass()) == bass && !is_tonic
    };
    let is_outer = first == last && pitch_class(first.bass()) == bass && first.inversion == 0;
    !inner.is_empty() && is_outer && inner.iter().all(is_pedal_six_four)
}
