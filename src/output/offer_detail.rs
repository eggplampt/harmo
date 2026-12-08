//! How an offered reading held at another level of detail relates to the strongest reading's segmentation.

use crate::engine::model::KeyHypothesisId;
use crate::engine::path::{SegmentReading, segment_covering};
use crate::engine::search::Analysis;
use crate::pitch::tpc_name;
use crate::score::slicing::Slice;
use serde::Serialize;

/// The role of a reading held at another level of detail than the beam's
/// (see `search::DetailConfig`), relative to the reading of the beam's best hypothesis.
#[derive(Serialize, Clone, PartialEq, Debug)]
pub struct DetailOutput {
    /// `finer` when the reading's chord spans part of the strongest reading's chord,
    /// `coarser` when it spans the strongest reading's chord and more,
    /// and `other` when the two chords overlap or share their span.
    pub segmentation: &'static str,
    /// The role in words, with the bass motion of a finer chord where it passes or neighbors.
    pub role: String,
}

/// Describes the role of `hypothesis` for slice `at` if it is held at another level of detail
/// in the beam after `beam_slice`.
pub fn detail_output(
    analysis: &Analysis,
    slices: &[Slice],
    (beam_slice, at): (usize, usize),
    hypothesis: KeyHypothesisId,
) -> Option<DetailOutput> {
    analysis.layers.key.detail(beam_slice)?.position(hypothesis)?;
    let top = analysis.layers.key.ranking(beam_slice)?.first()?;
    let own = segment_covering(analysis, slices, hypothesis, at)?;
    let top = segment_covering(analysis, slices, top, at)?;
    let (own_chord, top_chord) = (chord_name(&own), chord_name(&top));
    let ((own_start, own_end), (top_start, top_end)) = (own.slices, top.slices);
    let is_within = own_start >= top_start && own_end <= top_end;
    let is_over = own_start <= top_start && own_end >= top_end;
    Some(if is_within && own.slices != top.slices {
        let role = format!("a shorter {own_chord} within the strongest reading's {top_chord}");
        let role = match bass_motion(slices, own.slices, beam_slice) {
            Some(motion) => format!("{role} ({motion})"),
            None => role,
        };
        DetailOutput { segmentation: "finer", role }
    } else if is_over && own.slices != top.slices {
        let role =
            format!("{own_chord} over a longer span that takes in the strongest reading's {top_chord}");
        DetailOutput { segmentation: "coarser", role }
    } else {
        let role =
            format!("{own_chord}, with its boundaries placed apart from the strongest reading's {top_chord}");
        DetailOutput { segmentation: "other", role }
    })
}

fn chord_name(segment: &SegmentReading) -> String {
    format!("{} ({})", segment.label.figure(), segment.label.key.name())
}

/// Describes the bass of a brief segment, given by its first slice and the slice after its last,
/// as passing or neighboring when the basses on either side of it are a step away,
/// as heard by the slice `heard`.
/// Passing and neighbor chords arise from passing and neighbor tones in the bass
/// (Burstein and Straus 2016, ch. 24, p. 330).
fn bass_motion(slices: &[Slice], (first, end): (usize, usize), heard: usize) -> Option<String> {
    let is_heard = end <= heard;
    let before = slices.get(first.checked_sub(1)?)?.bass()?;
    let (own, after) = (slices[first].bass()?, slices.get(end).filter(|_| is_heard)?.bass()?);
    let (into, out) = (own.midi - before.midi, after.midi - own.midi);
    let is_step = |interval: i32| (1..=2).contains(&interval.abs());
    let kind = match (is_step(into), is_step(out)) {
        (true, true) if into.signum() == out.signum() => "passing",
        (true, true) => "neighbor",
        _ => return None,
    };
    let name = |note: &crate::score::slicing::SliceNote| tpc_name(note.tpc);
    Some(format!("{kind}: bass {} between {} and {}", name(own), name(before), name(after)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::test_layers::slice_of;

    /// A brief segment over slice 1 of three slices whose basses are the given notes.
    fn brief_bass(basses: [(&str, i32); 3]) -> Option<String> {
        let slices: Vec<Slice> = basses.iter().enumerate().map(|(i, &b)| slice_of(i as f64, &[b])).collect();
        bass_motion(&slices, (1, 2), 2)
    }

    #[test]
    fn a_bass_stepping_on_in_one_direction_is_passing() {
        assert_eq!(brief_bass([("C", 48), ("D", 50), ("E", 52)]).unwrap(), "passing: bass D between C and E");
    }

    #[test]
    fn a_bass_stepping_back_is_neighboring() {
        assert_eq!(
            brief_bass([("C", 48), ("D", 50), ("C", 48)]).unwrap(),
            "neighbor: bass D between C and C"
        );
    }

    #[test]
    fn a_leaping_bass_has_no_motion_named() {
        assert!(brief_bass([("C", 48), ("G", 55), ("C", 48)]).is_none());
    }
}
