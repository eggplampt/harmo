import type { AnalysisDocument, HeldSegment, KeyChangeReading } from "../analysisDocument";
import { finalKeyChangeOf, keyChangesHeldAt } from "../listening/heldKeyChanges";
import { segmentAt } from "../listening/listening";
import type { Selection } from "../selection";
import { pivotHint, pivotRevisedHint } from "../wording/pivotWords";
import type { Heard } from "./heard";
import type { LaneBox } from "./lane";
import { type NestedKey, isWithinNestedKey } from "./nestedKeys";

/** How long, in quarter notes, the box of a pivot chord is when the reading shown has no chord there. */
const UNKNOWN_LENGTH = 1;

/**
 * Builds a box under each pivot chord, labelled with the chord's Roman numeral in both keys.
 * For the final reading these are the pivot chords of its key changes.
 * For the listener at a moment they are those of the reading held then,
 * so a chord gets its double label at the moment the listener first hears it as a pivot.
 * A key change into or out of a tonicization shown nested in its key has no box, since the key stays.
 */
export function pivotBoxes(
  document: AnalysisDocument,
  heard: Heard,
  nested: NestedKey[] = [],
): LaneBox[] {
  if (!heard) return finalBoxes(document, nested);
  const segments = heard.listening.held[heard.slice] ?? [];
  return keyChangesHeldAt(document, heard.slice).flatMap(({ change, index }) => {
    if (isWithinNestedKey(change, nested)) return [];
    const final = finalKeyChangeOf(document, change);
    if (final) return pivotBox(change, segments, { kind: "pivot", change: final.index });
    const box = pivotBox(change, segments, { kind: "heldPivot", change: index });
    return box.map((kept) => ({ ...kept, hint: pivotRevisedHint(change), revised: true }));
  });
}

function finalBoxes(document: AnalysisDocument, nested: NestedKey[]): LaneBox[] {
  return (document.key_changes?.top ?? []).flatMap((change, index) =>
    isWithinNestedKey(change, nested)
      ? []
      : pivotBox(change, document.segments, { kind: "pivot", change: index }),
  );
}

/** Builds the box of a key change's pivot chord, or nothing for a key change without one. */
function pivotBox(
  change: KeyChangeReading,
  segments: HeldSegment[],
  selection: Selection,
): LaneBox[] {
  const { pivot } = change;
  if (!pivot) return [];
  return [
    {
      start: pivot.time,
      end: segmentAt(segments, pivot.time)?.end ?? pivot.time + UNKNOWN_LENGTH,
      label: `${pivot.from_figure} = ${pivot.to_figure}`,
      longLabel: `pivot ${pivot.label}`,
      hint: pivotHint(change),
      uncertain: false,
      texture: "plain",
      look: "pivot",
      selection,
    },
  ];
}
