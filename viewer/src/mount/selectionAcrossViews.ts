import type { AnalysisDocument } from "../analysisDocument";
import type { Heard } from "../lanes/heard";
import { cadencesHeldAt, finalCadenceOf } from "../listening/heldCadences";
import { finalKeyChangeOf, keyChangesHeldAt } from "../listening/heldKeyChanges";
import { endingsHeldAt, finalEndingAt } from "../listening/heldPhrases";
import { finalTonicizationOf, tonicizationsHeldAt } from "../listening/heldTonicizations";
import { segmentAt } from "../listening/listening";
import { isOfferedShown } from "../listening/offeredMarks";
import {
  type FinalSelection,
  type HeldSelection,
  type Selection,
  isHeldSelection,
  isOfferedSelection,
} from "../selection";

/**
 * Returns the selection that shows the same thing from a point of view: a label of the reading ranked first at the end
 * for the whole-piece view, or a label of what the listener holds for the listener at a moment.
 * It is undefined when that point of view has nothing to show for it.
 */
export function selectionFor(
  document: AnalysisDocument,
  heard: Heard,
  selection: Selection,
): Selection | undefined {
  if (isOfferedSelection(selection))
    return isOfferedShown(document, heard, selection) ? selection : undefined;
  if (heard) return isHeldSelection(selection) ? selection : heldFor(document, heard, selection);
  return isHeldSelection(selection) ? finalFor(document, selection) : selection;
}

/** Finds what the listener at a moment holds of a label of the reading ranked first at the end. */
function heldFor(
  document: AnalysisDocument,
  heard: NonNullable<Heard>,
  selection: FinalSelection,
): HeldSelection | undefined {
  const { slice } = heard;
  if (selection.kind === "reading" || selection.kind === "beat") {
    const span = document.segments[selection.span];
    const held = span && segmentAt(heard.listening.held[slice] ?? [], span.start);
    return held && { kind: "held", start: held.start, offer: null };
  }
  if (selection.kind === "cadence") {
    const found = cadencesHeldAt(document, slice).find(
      ({ cadence }) => finalCadenceOf(document, cadence)?.index === selection.cadence,
    );
    return found && { kind: "heldCadence", cadence: found.index };
  }
  if (selection.kind === "phrase") {
    const found = endingsHeldAt(document, slice).find(
      ({ ending }) => finalEndingAt(document, ending) === selection.phrase,
    );
    return found && { kind: "heldPhrase", phrase: found.index };
  }
  if (selection.kind === "pivot") {
    const found = keyChangesHeldAt(document, slice).find(
      ({ change }) => finalKeyChangeOf(document, change)?.index === selection.change,
    );
    return found && { kind: "heldPivot", change: found.index };
  }
  const found = tonicizationsHeldAt(document, slice).find(
    ({ tonicization }) =>
      finalTonicizationOf(document, tonicization)?.index === selection.tonicization,
  );
  return found && { kind: "heldTonicization", tonicization: found.index };
}

/** Finds what the reading ranked first at the end has of a label of what the listener held. */
function finalFor(
  document: AnalysisDocument,
  selection: HeldSelection,
): FinalSelection | undefined {
  if (selection.kind === "held" || selection.kind === "heldBeat") {
    const span = document.segments.findLastIndex((segment) => segment.start <= selection.start);
    return span < 0 ? undefined : { kind: "reading", span, offer: null };
  }
  if (selection.kind === "heldCadence") {
    const held = document.cadences.held?.[selection.cadence];
    const final = held && finalCadenceOf(document, held);
    return final && { kind: "cadence", cadence: final.index };
  }
  if (selection.kind === "heldPhrase") {
    const held = document.phrases.held?.[selection.phrase];
    const final = held ? finalEndingAt(document, held) : -1;
    return final < 0 ? undefined : { kind: "phrase", phrase: final };
  }
  if (selection.kind === "heldPivot") {
    const held = document.key_changes?.held[selection.change];
    const final = held && finalKeyChangeOf(document, held);
    return final && { kind: "pivot", change: final.index };
  }
  if (selection.kind === "heldTonicization") {
    const held = document.tonicizations?.held[selection.tonicization];
    const final = held && finalTonicizationOf(document, held);
    return final && { kind: "tonicization", tonicization: final.index };
  }
  return undefined;
}
