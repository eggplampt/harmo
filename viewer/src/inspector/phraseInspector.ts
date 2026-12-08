import type { PhraseAlternative } from "../analysisDocument";
import { el } from "../dom/element";
import { phraseFavourWords } from "../wording/phraseFavourWords";
import { phraseStatusSentence } from "../wording/statusSentence";
import { findingEntry } from "./cadenceInspector";
import type { InspectorContext } from "./inspectorContext";
import { section, signed } from "./parts";

/** Builds the inspector for a phrase ending: what each rule found and where else it could fall. */
export function phraseInspector(context: InspectorContext, index: number): Node[] {
  const ending = context.document.phrases.top[index]!;
  const isOpen = ending.status === "Interpretive";
  const findings = ending.trace.map((finding) =>
    findingEntry(context, finding, signed(finding.score ?? 0)),
  );
  const note = "Positive scores favour an ending here; negative ones count against it.";
  return [
    el("h2", "", ["Phrase ending", isOpen ? el("span", "q", " ?") : null]),
    el("p", "insp-place", `${context.place(ending)}, favoured by ${phraseFavourWords(ending)}`),
    el("p", "insp-status", phraseStatusSentence(ending)),
    section("What each rule found", findings, note),
    alternativesSection(context, ending.alternatives),
  ].filter((node): node is HTMLElement => node !== null);
}

function alternativesSection(
  context: InspectorContext,
  alternatives: PhraseAlternative[],
): HTMLElement | null {
  if (alternatives.length === 0) return null;
  const rows = alternatives.map((alternative) => {
    const name = alternative.place
      ? `Ending at ${context.place(alternative.place)} instead`
      : "No ending here";
    const gap = el("span", "value", `${alternative.score_gap.toFixed(1)} behind`);
    return el("div", "offer static", [el("span", "name", name), gap]);
  });
  return section(
    "Other ways to divide the phrases",
    rows,
    "The nearest first, with how far each stands behind.",
  );
}
