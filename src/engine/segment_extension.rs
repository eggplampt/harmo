//! How a chord segment grows slice by slice: its duration, the chord members it has heard,
//! and the bass that the bass rules decide.

use super::bass::{Bass, BassNote};
use super::model::{ChordSegment, HeldBass};
use super::moment::Moment;
use super::ruleset::RuleSet;
use crate::score::slicing::Slice;
use crate::theory::chord::Chord;

/// Returns the segment that a chord opens on the moment's slice.
pub fn open_segment(chord: Chord, moment: &Moment, rules: &RuleSet) -> ChordSegment {
    let start = moment.index as u32;
    let empty = ChordSegment {
        chord,
        start,
        duration: 0.0,
        members_heard: 0,
        bass: Bass::default(),
        held_bass: None,
    };
    extend_segment(hear_remembered_bass(empty, moment, rules), moment.slice(), rules)
}

/// Hands the bass rules the bass remembered below the moment's slice, if it is a chord tone.
fn hear_remembered_bass(mut segment: ChordSegment, moment: &Moment, rules: &RuleSet) -> ChordSegment {
    let Some(held) = moment.layers.bass.get(moment.index).and_then(|memory| memory.remembered) else {
        return segment;
    };
    let Some(member) = segment.chord.member_index(held.tpc) else {
        return segment;
    };
    let heard = BassNote {
        midi: held.midi,
        tpc: held.tpc,
        member,
        is_slice_bass: false,
        attacked: false,
        is_bass_part: false,
        metric_level: 0,
        opens_segment: true,
        remembered: true,
    };
    segment.bass = rules.chord.hear_bass(segment.bass, &heard);
    segment
}

/// Returns the lowest note of the moment's slice if it sounded on, held or struck again,
/// as the lowest note of the slice before, under the previous segment of another chord.
pub fn held_bass_after(previous: &ChordSegment, chord: Chord, moment: &Moment) -> Option<HeldBass> {
    let before = moment.slices.get(moment.index.checked_sub(1)?)?.bass()?;
    let now = moment.slice().bass()?;
    if previous.chord == chord || before.midi != now.midi {
        return None;
    }
    let began_as_chord_tone = match previous.held_bass {
        Some(held) if held.midi == now.midi => held.began_as_chord_tone,
        _ => previous.chord.member_index_enharmonic(now.tpc).is_some(),
    };
    Some(HeldBass { midi: now.midi, tpc: now.tpc, began_as_chord_tone })
}

/// Returns a segment extended by one more slice.
pub fn extend_segment(mut segment: ChordSegment, slice: &Slice, rules: &RuleSet) -> ChordSegment {
    let lowest = slice.bass().map(|n| n.midi);
    let bass_part = slice.notes.iter().map(|n| n.part).max();
    let opens_segment = segment.duration == 0.0;
    segment.duration += slice.duration;
    for note in &slice.notes {
        let Some(member) = segment.chord.member_index(note.tpc) else {
            continue;
        };
        segment.members_heard |= 1 << member;
        let (midi, tpc, metric_level) = (note.midi, note.tpc, slice.metric_level);
        let is_slice_bass = lowest == Some(midi);
        let is_bass_part = bass_part == Some(note.part);
        let attacked = note.attacked;
        let heard = BassNote {
            midi,
            tpc,
            member,
            is_slice_bass,
            attacked,
            is_bass_part,
            metric_level,
            opens_segment,
            remembered: false,
        };
        segment.bass = rules.chord.hear_bass(segment.bass, &heard);
    }
    segment
}
