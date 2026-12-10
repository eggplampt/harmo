//! Offers the first reading with the bass its segment had when the moment's beat was heard, where the segment's
//! bass has since been taken by a lower chord tone struck later. A segment's bass is decided over the whole
//! segment, so a chord heard over one bass at the beat, such as V4/3 with the fifth below, is offered two bars on
//! over the lower note heard later in the same harmony. The bass struck with the chord is the primary one
//! (Kostka, Payne and Almén 2023, p. 115), and what was heard as the bass at the beat is what a listener
//! heard there.

use crate::engine::model::KeyHypothesisId;
use crate::heard::Heard;
use crate::theory::label::Label;

/// The metric level from which a slice's onset counts as a beat.
const BEAT_LEVEL: u8 = 2;
/// How far past the moment the beat may run, in quarter notes.
const BEAT_SPAN: f64 = 2.0;

/// Returns the first reading with the bass its segment had heard by the end of the moment's beat,
/// where it differs from the bass the segment has now.
pub fn heard_bass_reading(
    heard: &Heard,
    (holder, first): (KeyHypothesisId, &Label),
) -> Option<(KeyHypothesisId, Label)> {
    let segment = heard.segment_at(holder, heard.now())?;
    let then = heard.chord_heard_by(holder, end_of_beat(heard));
    let is_same_segment = then.start == segment.heard.start && then.chord == segment.heard.chord;
    let bass = then.bass_tpc();
    let label = Label::new(first.key, first.tonicized, segment.heard.chord, bass);
    (is_same_segment && bass != segment.heard.bass_tpc() && label != *first).then_some((holder, label))
}

/// Returns the last slice of the beat that holds the moment: the slice before the next beat, within two quarter
/// notes of the moment and among the slices heard.
fn end_of_beat(heard: &Heard) -> usize {
    let (slices, now) = (heard.slices(), heard.now());
    let limit = slices[now].start + BEAT_SPAN;
    (now + 1..=heard.last())
        .take_while(|&i| slices[i].metric_level < BEAT_LEVEL && slices[i].start < limit)
        .last()
        .unwrap_or(now)
}
