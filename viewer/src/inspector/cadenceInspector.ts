import type { Cadence, CadenceAlternative, CadenceChord, Finding } from "../analysisDocument";
import { el } from "../dom/element";
import { cadenceKindWords, cadenceWords } from "../wording/readingWords";
import { cadenceStatusSentence } from "../wording/statusSentence";
import type { InspectorContext } from "./inspectorContext";
import { section } from "./parts";
import { ruleDetails, ruleName } from "./ruleDetails";

const ROLE_WORDS: Record<string, string> = {
  preceding: "before the dominant",
  cadential_six_four: "cadential six-four",
  dominant: "dominant",
  arrival: "arrival",
  resolution: "resolution",
};

/** Builds the inspector for a cadence: its chords, what each rule found, and how else it may be heard. */
export function cadenceInspector(context: InspectorContext, index: number): Node[] {
  const cadence = context.document.cadences.top[index]!;
  const isOpen = cadence.status === "Interpretive";
  const kind = cadenceKindWords(cadence.kind);
  return [
    el("h2", "", [cadenceWords(cadence), isOpen ? el("span", "q", " ?") : null]),
    el("p", "insp-place", `${capitalize(kind)}, arriving at ${context.place(cadence)}`),
    el("p", "insp-status", cadenceStatusSentence(cadence)),
    section("Chords", [
      el(
        "table",
        "chords",
        cadence.chords.map((chord) => chordRow(context, cadence, chord)),
      ),
    ]),
    section(
      "What each rule found",
      cadence.trace.map((finding) => findingEntry(context, finding)),
    ),
    alternativesSection(context, cadence),
  ].filter((node): node is HTMLElement => node !== null);
}

function chordRow(context: InspectorContext, cadence: Cadence, chord: CadenceChord): HTMLElement {
  const figure = chord.key === cadence.key ? chord.figure : `${chord.figure} in ${chord.key}`;
  return el("tr", "", [
    el("td", "role", ROLE_WORDS[chord.role] ?? chord.role),
    el("td", "figure", figure),
    el("td", "place", context.place({ time: chord.time, measure: "" })),
  ]);
}

/** Builds a rule's finding, with an optional score after it. */
export function findingEntry(
  context: InspectorContext,
  finding: Finding,
  value?: string,
): HTMLElement {
  const line = [
    ruleName(finding.rule),
    el("span", "found", finding.found),
    value ? el("span", "value", value) : "",
  ];
  return ruleDetails(context.catalog, finding.rule, line);
}

function alternativesSection(context: InspectorContext, cadence: Cadence): HTMLElement | null {
  if (cadence.alternatives.length === 0) return null;
  const entries = cadence.alternatives.map((alternative) => alternativeEntry(context, alternative));
  return section(
    "Other ways to hear it",
    entries,
    "The nearest first, with how far each stands behind.",
  );
}

function alternativeEntry(context: InspectorContext, alternative: CadenceAlternative): HTMLElement {
  const name = alternative.cadence ? cadenceWords(alternative.cadence) : "No cadence";
  const at =
    alternative.time === undefined
      ? ""
      : `, arriving at ${context.place({ time: alternative.time, measure: "" })}`;
  const origin = alternative.within_reading
    ? "The same chords allow this hearing; the rules rank it below."
    : "Another reading of the chords around the arrival implies this.";
  const gap = alternative.score_gap === null ? "" : `${alternative.score_gap.toFixed(1)} behind`;
  return el("div", "alternative", [
    el("div", "offer static", [el("span", "name", `${name}${at}`), el("span", "value", gap)]),
    el("p", "insp-note", origin),
    ...alternative.trace.map((finding) => findingEntry(context, finding)),
  ]);
}

function capitalize(text: string): string {
  return text.charAt(0).toUpperCase() + text.slice(1);
}
