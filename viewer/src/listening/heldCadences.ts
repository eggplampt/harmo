import type { AnalysisDocument, Cadence, HeldCadence } from "../analysisDocument";

/** Returns the cadences that the reading held after a slice has, with their index in the document. */
export function cadencesHeldAt(
  document: AnalysisDocument,
  slice: number,
): { cadence: HeldCadence; index: number }[] {
  return (document.cadences.held ?? [])
    .map((cadence, index) => ({ cadence, index }))
    .filter(({ cadence }) =>
      cadence.moments.some(([first, last]) => first <= slice && slice <= last),
    );
}

/** Returns the cadence of the final reading that a held cadence is, with its index, if the final reading keeps it. */
export function finalCadenceOf(
  document: AnalysisDocument,
  held: HeldCadence,
): { cadence: Cadence; index: number } | undefined {
  const index = document.cadences.top.findIndex(
    (top) => top.slice === held.slice && top.kind === held.kind && top.key === held.key,
  );
  const cadence = document.cadences.top[index];
  return cadence ? { cadence, index } : undefined;
}

/** Returns the slice after which the listener gave a held cadence up, or undefined while it is held to the end. */
export function givenUpAfter(held: HeldCadence, lastSlice: number): number | undefined {
  const last = Math.max(...held.moments.map(([, end]) => end));
  return last >= lastSlice ? undefined : last;
}
