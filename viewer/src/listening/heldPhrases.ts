import type { AnalysisDocument, HeldPlace, Place } from "../analysisDocument";

/** A phrase ending that the listener held, with its index in the document. */
export interface IndexedHeldEnding {
  ending: HeldPlace;
  index: number;
}

/** Returns the phrase endings of the division held after a slice, in time order. */
export function endingsHeldAt(document: AnalysisDocument, slice: number): IndexedHeldEnding[] {
  return (document.phrases.held ?? [])
    .map((ending, index) => ({ ending, index }))
    .filter(({ ending }) =>
      ending.moments.some(([first, last]) => first <= slice && slice <= last),
    );
}

/** Returns the index of the first-ranked reading's phrase ending at a place, or -1 when it has none there. */
export function finalEndingAt(document: AnalysisDocument, place: Place): number {
  return document.phrases.top.findIndex((ending) => ending.slice === place.slice);
}

/** Returns the phrase endings that the listener held at some moment and the reading ranked first at the end does not keep. */
export function endingsGivenUp(document: AnalysisDocument): IndexedHeldEnding[] {
  return (document.phrases.held ?? [])
    .map((ending, index) => ({ ending, index }))
    .filter(({ ending }) => finalEndingAt(document, ending) < 0);
}

/**
 * Returns the slice after which the listener first held a phrase ending at a place,
 * or undefined when the document does not say or the ending was never held.
 */
export function endingFirstHeldAfter(document: AnalysisDocument, place: Place): number | undefined {
  const held = document.phrases.held?.find((ending) => ending.slice === place.slice);
  const firsts = held?.moments.map(([first]) => first) ?? [];
  return firsts.length > 0 ? Math.min(...firsts) : undefined;
}

/** Returns the first and the last slice after which the listener held an ending. */
export function heldBetween(ending: HeldPlace): [number, number] {
  const firsts = ending.moments.map(([first]) => first);
  const lasts = ending.moments.map(([, last]) => last);
  return [Math.min(...firsts), Math.max(...lasts)];
}
