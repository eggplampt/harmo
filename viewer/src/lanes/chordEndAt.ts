import type { AnalysisDocument } from "../analysisDocument";

/** The longest stretch, in quarter notes, that a box extends past the chord it arrives on. */
const LONGEST_ARRIVAL = 1;

/** Returns where the chord sounding at a time ends, at most a quarter note later. */
export function chordEndAt(document: AnalysisDocument, time: number): number {
  const span = document.segments.find((segment) => segment.start <= time && time < segment.end);
  return Math.min(span?.end ?? time + LONGEST_ARRIVAL, time + LONGEST_ARRIVAL);
}
