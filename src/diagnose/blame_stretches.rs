//! Finds the stretches of a piece where the reading held at the moment and the reading ranked first at the end differ
//! and exactly one of them is right: spoiled (right at the moment) or corrected (right at the end).

use super::piece_context::PieceContext;
use crate::bench::metrics::is_exact_match;
use crate::theory::label::Label;

/// A maximal run of contiguous slices with the same flow and the same pair of readings.
#[derive(Clone, Debug)]
pub struct Stretch {
    pub flow: &'static str,
    /// The first and last slice.
    pub slices: (usize, usize),
    /// The first frame, for the labels and the measure.
    pub frame: usize,
    pub frames: u64,
    /// The reading held at the moment and the reading ranked first at the end.
    pub moment: Option<Label>,
    pub top: Option<Label>,
}

pub const SPOILED: &str = "spoiled";
pub const CORRECTED: &str = "corrected";

/// Gathers the stretches from the reading held at the moment at each frame.
pub fn find_stretches(context: &PieceContext, now: &[Option<Label>]) -> Vec<Stretch> {
    let mut stretches: Vec<Stretch> = Vec::new();
    for (frame, expert) in context.main_frames().iter().enumerate() {
        let right = |labels: &[Option<Label>]| {
            expert.is_some_and(|e| labels[frame].is_some_and(|l| is_exact_match(&l, &e)))
        };
        let flow = match (right(now), right(&context.top)) {
            (true, false) => SPOILED,
            (false, true) => CORRECTED,
            _ => continue,
        };
        let (slice, moment, top) = (context.frame_slices[frame], now[frame], context.top[frame]);
        match stretches.last_mut() {
            Some(last) if continues(last, (flow, slice, moment, top)) => {
                last.slices.1 = slice;
                last.frames += 1;
            }
            _ => stretches.push(Stretch { flow, slices: (slice, slice), frame, frames: 1, moment, top }),
        }
    }
    stretches
}

fn continues(
    last: &Stretch,
    (flow, slice, moment, top): (&str, usize, Option<Label>, Option<Label>),
) -> bool {
    last.flow == flow && slice <= last.slices.1 + 1 && last.moment == moment && last.top == top
}
