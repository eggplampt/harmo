import type {
  AnalysisDocument,
  HeldTonicization,
  Tonicization,
  TonicizationReading,
} from "../analysisDocument";

/** A tonicization of `tonicizations.held`, with its index in the document. */
export interface IndexedHeldTonicization {
  tonicization: HeldTonicization;
  index: number;
}

/** Returns the tonicizations that the reading held after a slice has, with their index in the document. */
export function tonicizationsHeldAt(
  document: AnalysisDocument,
  slice: number,
): IndexedHeldTonicization[] {
  return (document.tonicizations?.held ?? [])
    .map((tonicization, index) => ({ tonicization, index }))
    .filter(({ tonicization }) =>
      tonicization.moments.some(([first, last]) => first <= slice && slice <= last),
    );
}

/** Reports whether two readings turn toward the same key within the same key from the same place. */
export function isSameTurn(a: TonicizationReading, b: TonicizationReading): boolean {
  return a.start === b.start && a.home === b.home && a.key === b.key;
}

/** Returns the tonicization of the reading ranked first at the end that a held one became, with its index, if any. */
export function finalTonicizationOf(
  document: AnalysisDocument,
  held: TonicizationReading,
): { tonicization: Tonicization; index: number } | undefined {
  const index = (document.tonicizations?.top ?? []).findIndex((top) => isSameTurn(top, held));
  const tonicization = document.tonicizations?.top[index];
  return tonicization ? { tonicization, index } : undefined;
}
