import type { HeldSegment } from "../analysisDocument";

/** The longest stretch, in quarter notes, that a box extends past the chord it arrives on. */
const LONGEST_ARRIVAL = 1;

/** Returns where the chord that a reading has sounding at a time ends, at most a quarter note later. */
export function chordEndAt(segments: HeldSegment[], time: number): number {
  const span = segments.find((segment) => segment.start <= time && time < segment.end);
  return Math.min(span?.end ?? time + LONGEST_ARRIVAL, time + LONGEST_ARRIVAL);
}
