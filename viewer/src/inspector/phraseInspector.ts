import type { PhraseAlternative } from "../analysisDocument";
import { el } from "../dom/element";
import { heldBetween } from "../listening/heldPhrases";
import { phraseFavourSentence } from "../wording/phraseFavourWords";
import { phraseStatusSentence } from "../wording/statusSentence";
import { findingEntry } from "./cadenceInspector";
import type { InspectorContext } from "./inspectorContext";
import { section, signed } from "./parts";

/** Builds the inspector for a phrase ending: what each rule found and where else it could fall. */
export function phraseInspector(context: InspectorContext, index: number): Node[] {
  const ending = context.document.phrases.top[index]!;
  const findings = ending.trace.map((finding) =>
    findingEntry(context, finding, signed(finding.score ?? 0)),
  );
  const note = "Positive scores favour an ending here; negative ones count against it.";
  return [
    el("h2", "", "Phrase ending"),
    el(
      "p",
      "insp-place",
      `The phrase ends at ${context.place(ending)}. ${phraseFavourSentence(ending)}`,
    ),
    el("p", "insp-status", phraseStatusSentence(ending)),
    section("What each rule found", findings, note),
    alternativesSection(context, ending.alternatives),
  ].filter((node): node is HTMLElement => node !== null);
}

/** Builds the inspector for a phrase ending the listener held for a while and the final reading does not keep. */
export function heldPhraseInspector(context: InspectorContext, index: number): Node[] {
  const { listening } = context;
  const ending = context.document.phrases.held?.[index];
  if (!listening || !ending) return [];
  const [first, last] = heldBetween(ending);
  const placeOf = (slice: number) => {
    const found = listening.slices[slice]!;
    return context.place({ time: found.start, measure: found.measure });
  };
  const until = listening.slices[last + 1] ? ` until ${placeOf(last + 1)}` : "";
  return [
    el("h2", "", "Phrase ending"),
    el("p", "insp-place", context.place(ending)),
    el(
      "p",
      "insp-status",
      `Heard as a phrase ending at the time, revised later. The listener heard it from ${placeOf(first)}${until}.`,
    ),
    section("What replaced it", [
      el(
        "p",
        "",
        "Later music changed how the phrases divide: the final reading has no phrase ending here.",
      ),
    ]),
    section("Rules", [
      el(
        "p",
        "insp-note",
        "The analysis lists what each rule found only for the phrase endings of the final reading.",
      ),
    ]),
  ];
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
    "Other readings of this phrase ending",
    rows,
    "The nearest first, with how far each stands behind.",
  );
}
