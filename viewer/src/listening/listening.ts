import type { AnalysisDocument, HeldSegment, Slice } from "../analysisDocument";
import { isSameReading } from "../wording/readingWords";

/** What the listener held as the piece went on: for each slice, the whole reading held after it. */
export interface Listening {
  slices: Slice[];
  /** The segments held after each slice, in time order. Unchanged segments are shared between slices. */
  held: HeldSegment[][];
}

/** Rebuilds the reading held after every slice, or returns undefined for a document without moments. */
export function listeningOf(document: AnalysisDocument): Listening | undefined {
  const { slices, moments } = document;
  if (!slices || !moments || slices.length === 0 || moments.length !== slices.length)
    return undefined;
  const held: HeldSegment[][] = [];
  let current: HeldSegment[] = [];
  for (const moment of moments) {
    current = withChangedTail(current, moment.segments);
    held.push(current);
  }
  return { slices, held };
}

/** Replaces the segments from the first listed one on, and keeps those before it. */
function withChangedTail(held: HeldSegment[], listed: HeldSegment[]): HeldSegment[] {
  const first = listed[0];
  if (!first) return held;
  const kept = firstIndexFrom(held, first.start);
  return [...held.slice(0, kept), ...listed];
}

/** Finds by bisection the first segment that starts at or after a time. */
function firstIndexFrom(segments: HeldSegment[], time: number): number {
  let [low, high] = [0, segments.length];
  while (low < high) {
    const middle = (low + high) >> 1;
    if (segments[middle]!.start < time) low = middle + 1;
    else high = middle;
  }
  return low;
}

/** Returns the index of the slice sounding at a time: the last slice of the piece from its end on. */
export function sliceAt(listening: Listening, time: number): number {
  const { slices } = listening;
  let [low, high] = [0, slices.length - 1];
  while (low < high) {
    const middle = (low + high + 1) >> 1;
    if (slices[middle]!.start <= time) low = middle;
    else high = middle - 1;
  }
  return low;
}

/** Returns the segment that covers a time in a reading, if any. */
export function segmentAt<Segment extends HeldSegment>(
  segments: Segment[],
  time: number,
): Segment | undefined {
  const index = firstIndexFrom(segments, time + 1e-9) - 1;
  const segment = segments[index];
  return segment && time < segment.end ? segment : undefined;
}

/** Reports whether two segments are the same chord begun at the same place, whatever their length. */
export function isSameChord(a: HeldSegment, b: HeldSegment): boolean {
  return a.start === b.start && isSameReading(a.reading, b.reading);
}
