import type { KeyChange } from "../analysisDocument";
import { el } from "../dom/element";
import { isWithinNestedKey, nestedKeysAt } from "../lanes/nestedKeys";
import { keyChangeHeldBetween } from "../listening/heldKeyChanges";
import {
  PIVOT_MEANING,
  keyChangeSentence,
  pivotFinalSentence,
  pivotHeardSentence,
  pivotHeldSentence,
  pivotStatusSentence,
} from "../wording/pivotWords";
import { findingEntry } from "./cadenceInspector";
import type { InspectorContext } from "./inspectorContext";
import { chordLine, section } from "./parts";

const FINDINGS_NOTE = "Open a rule for what it says and its source.";

/** Builds the inspector for the pivot chord of a key change: what a pivot chord is and why this chord is one. */
export function pivotInspector(context: InspectorContext, index: number): Node[] {
  const change = context.document.key_changes?.top[index];
  const span = context.document.segments[change?.pivot_span ?? -1];
  if (!change?.pivot || !span) return [];
  const heard = change.heard ? context.place(change.heard) : undefined;
  const open = el("button", "link", "Open this chord's Roman-numeral reading, with its rules", {
    type: "button",
  });
  open.addEventListener("click", () =>
    context.select({ kind: "reading", span: change.pivot_span!, offer: null }),
  );
  return [
    el("h2", "", change.pivot.label),
    el("p", "insp-place", `Pivot chord at ${context.place(change.pivot)}`),
    chordLine(span.reading),
    el("p", "insp-status", pivotStatusSentence(change)),
    section("What a pivot chord is", [el("p", "", PIVOT_MEANING)]),
    section("Why this chord is the pivot", findingsOf(context, change), FINDINGS_NOTE),
    section("When the listener heard it", [
      el("p", "", `${pivotHeardSentence(change, heard)} ${pivotFinalSentence(span.reading)}`),
      el("p", "", [open]),
    ]),
  ].filter((node): node is HTMLElement => node !== null);
}

function findingsOf(context: InspectorContext, change: KeyChange): HTMLElement[] {
  return change.trace.map((finding) => findingEntry(context, finding));
}

/** Builds the inspector for a pivot chord the listener heard for a while and the final reading does not keep. */
export function heldPivotInspector(context: InspectorContext, index: number): Node[] {
  const { listening } = context;
  const change = context.document.key_changes?.held[index];
  if (!listening || !change?.pivot) return [];
  const [first, last] = keyChangeHeldBetween(change);
  const placeOf = (slice: number) => {
    const found = listening.slices[slice]!;
    return context.place({ time: found.start, measure: found.measure });
  };
  const until = listening.slices[last + 1] ? placeOf(last + 1) : undefined;
  return [
    el("h2", "", change.pivot.label),
    el("p", "insp-place", `Pivot chord at ${context.place(change.pivot)}`),
    el("p", "insp-status", pivotHeldSentence(placeOf(first), until)),
    section("What replaced it", [
      el(
        "p",
        "",
        "Later music changed the hearing of the keys around this chord: the final reading does not pass from one key to the other through it.",
      ),
    ]),
    section("What a pivot chord is", [el("p", "", PIVOT_MEANING)]),
  ];
}

/**
 * Builds the note on a span of the final reading that a key change touches:
 * the span is the pivot chord, or the new key begins with it.
 * The way into or out of a tonicization is not a key change, so it has no note.
 */
export function keyChangeSection(context: InspectorContext, span: number): HTMLElement | null {
  const changes = context.document.key_changes?.top ?? [];
  const index = changes.findIndex((change) => change.pivot_span === span || change.span === span);
  const change = changes[index];
  if (!change || isWithinNestedKey(change, nestedKeysAt(context.document, undefined))) return null;
  const place = change.pivot ? context.place(change.pivot) : "";
  const sentence = keyChangeSentence(change, change.pivot_span === span, place);
  if (!change.pivot)
    return section("Key change", [el("p", "", sentence), ...findingsOf(context, change)]);
  const open = el("button", "link", "Open the pivot chord", { type: "button" });
  open.addEventListener("click", () => context.select({ kind: "pivot", change: index }));
  return section("Key change", [el("p", "", [sentence, " ", open])]);
}
