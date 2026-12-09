import type {
  AnalysisDocument,
  HeldKeyChange,
  KeyChange,
  KeyChangeReading,
} from "../analysisDocument";

/** A key change of `key_changes.held`, with its index in the document. */
export interface IndexedHeldKeyChange {
  change: HeldKeyChange;
  index: number;
}

/** Returns the key changes that the reading held after a slice has, with their index in the document. */
export function keyChangesHeldAt(
  document: AnalysisDocument,
  slice: number,
): IndexedHeldKeyChange[] {
  return (document.key_changes?.held ?? [])
    .map((change, index) => ({ change, index }))
    .filter(({ change }) =>
      change.moments.some(([first, last]) => first <= slice && slice <= last),
    );
}

/**
 * Reports whether two readings pass between the same keys through the same pivot chord,
 * wherever each of them begins the new key.
 */
export function hasSamePivot(a: KeyChangeReading, b: KeyChangeReading): boolean {
  if (!a.pivot || !b.pivot) return false;
  const isSameChord = a.pivot.time === b.pivot.time && a.pivot.chord === b.pivot.chord;
  return a.from === b.from && a.to === b.to && isSameChord;
}

/** Returns the key change of the reading ranked first at the end that has the pivot chord of a held one, with its index, if any. */
export function finalKeyChangeOf(
  document: AnalysisDocument,
  held: KeyChangeReading,
): { change: KeyChange; index: number } | undefined {
  const index = (document.key_changes?.top ?? []).findIndex((top) => hasSamePivot(top, held));
  const change = document.key_changes?.top[index];
  return change ? { change, index } : undefined;
}

/** Returns the first and the last slice after which the listener held a key change or a tonicization. */
export function keyChangeHeldBetween(change: Pick<HeldKeyChange, "moments">): [number, number] {
  const firsts = change.moments.map(([first]) => first);
  const lasts = change.moments.map(([, last]) => last);
  return [Math.min(...firsts), Math.max(...lasts)];
}
