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

/** Returns the cadence of the reading ranked first at the end that a held cadence is, with its index, if the reading ranked first at the end keeps it. */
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

/**
 * Returns the slice after which the listener first held a cadence of the reading ranked first at the end,
 * or undefined for a cadence that was not heard at the time and only found later.
 */
export function firstHeldAfter(document: AnalysisDocument, cadence: Cadence): number | undefined {
  const firsts = (document.cadences.held ?? [])
    .filter(
      (held) =>
        held.slice === cadence.slice && held.kind === cadence.kind && held.key === cadence.key,
    )
    .flatMap((held) => held.moments.map(([first]) => first));
  return firsts.length > 0 ? Math.min(...firsts) : undefined;
}

/** Returns the slice after which the listener gave a held cadence up, or undefined while it is held to the end. */
export function givenUpAfter(held: HeldCadence, lastSlice: number): number | undefined {
  const last = Math.max(...held.moments.map(([, end]) => end));
  return last >= lastSlice ? undefined : last;
}
