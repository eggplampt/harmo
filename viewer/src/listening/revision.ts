import type { AnalysisDocument, HeldSegment } from "../analysisDocument";
import { type Listening, isSameChord, segmentAt } from "./listening";

/** How a segment held at some moment fared: how long the listener held it, and what the final reading has in its place. */
export interface Revision {
  /** The first and last slice after which the listener held the segment at this length or longer. */
  heldFrom: number;
  heldUntil: number;
  /** The spans of the final reading over the segment's stretch of music. */
  replacedBy: HeldSegment[];
}

/**
 * Reports whether the final reading keeps a held segment:
 * it has the same chord begun at the same place, lasting at least as long.
 */
export function isKept(document: AnalysisDocument, held: HeldSegment): boolean {
  const final = segmentAt(document.segments, held.start);
  return final !== undefined && isSameChord(final, held) && final.end >= held.end;
}

/** Follows a segment held after a slice back and forth through the moments to find how long it was held. */
export function revisionOf(
  document: AnalysisDocument,
  listening: Listening,
  moment: number,
  held: HeldSegment,
): Revision {
  const holds = (at: number) => {
    const segment = segmentAt(listening.held[at] ?? [], held.start);
    return segment !== undefined && isSameChord(segment, held);
  };
  let [heldFrom, heldUntil] = [moment, moment];
  while (heldFrom > 0 && holds(heldFrom - 1)) heldFrom -= 1;
  while (heldUntil < listening.held.length - 1 && holdsAsLong(listening, heldUntil + 1, held))
    heldUntil += 1;
  const replacedBy = document.segments.filter(
    (span) => span.start < held.end && span.end > held.start,
  );
  return { heldFrom, heldUntil, replacedBy };
}

function holdsAsLong(listening: Listening, at: number, held: HeldSegment): boolean {
  const segment = segmentAt(listening.held[at] ?? [], held.start);
  return segment !== undefined && isSameChord(segment, held) && segment.end >= held.end;
}
