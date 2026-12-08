import { el } from "../dom/element";
import type { Selection } from "../selection";
import { cadenceInspector } from "./cadenceInspector";
import { heldCadenceInspector, heldInspector } from "./heldInspector";
import type { InspectorContext } from "./inspectorContext";
import { heldPhraseInspector, phraseInspector } from "./phraseInspector";
import { numeralInspector } from "./numeralInspector";
import { heldPivotInspector, pivotInspector } from "./pivotInspector";
import { heldTonicizationInspector, tonicizationInspector } from "./tonicizationInspector";

/** Fills the inspector panel for a selection, or hides it when nothing is selected. */
export function showInspector(
  panel: HTMLElement,
  context: InspectorContext,
  selection: Selection | null,
  onClose: () => void,
): void {
  panel.hidden = selection === null;
  if (!selection) return panel.replaceChildren();
  const close = el("button", "insp-close", "×", {
    type: "button",
    "aria-label": "Close the inspector",
  });
  close.addEventListener("click", onClose);
  panel.replaceChildren(close, ...sectionsFor(context, selection));
  panel.scrollTop = 0;
}

function sectionsFor(context: InspectorContext, selection: Selection): Node[] {
  if (selection.kind === "reading")
    return numeralInspector(context, selection.span, selection.offer);
  if (selection.kind === "cadence") return cadenceInspector(context, selection.cadence);
  if (selection.kind === "phrase") return phraseInspector(context, selection.phrase);
  if (selection.kind === "pivot") return pivotInspector(context, selection.change);
  if (selection.kind === "heldPivot") return heldPivotInspector(context, selection.change);
  if (selection.kind === "tonicization")
    return tonicizationInspector(context, selection.tonicization);
  if (selection.kind === "heldTonicization")
    return heldTonicizationInspector(context, selection.tonicization);
  if (selection.kind === "held") return heldInspector(context, selection.moment, selection.index);
  if (selection.kind === "heldPhrase") return heldPhraseInspector(context, selection.phrase);
  return heldCadenceInspector(context, selection.cadence);
}

export { placeRankMarkers } from "./rankSection";
