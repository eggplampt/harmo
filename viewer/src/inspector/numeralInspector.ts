import type { KeyStatus, PrunedAlternative } from "../analysisDocument";
import type { Catalog } from "../catalog";
import { el } from "../dom/element";
import { detailSentence } from "../wording/detailWords";
import { droppedWords } from "../wording/droppedWords";
import { readingInKey } from "../wording/readingWords";
import { givenUpSummary } from "../wording/countSentences";
import { keyEvidenceNote, keyOpenSentences, keyOpenTitle } from "../wording/rivalryWords";
import { otherReadingSentence, readingStatusSentence } from "../wording/statusSentence";
import type { InspectorContext } from "./inspectorContext";
import { chordLine, divergingBar, section } from "./parts";
import { keyChangeSection } from "./pivotInspector";
import { rankSection } from "./rankSection";
import { ruleDetails, ruleName } from "./ruleDetails";
import { rulesSection } from "./rulesSection";
import { offeredSection } from "./offeredSection";
import { tonicizationSection } from "./tonicizationInspector";

/** Builds the inspector for a Roman-numeral reading of a span: the final reading's, or another one offered for the span. */
export function numeralInspector(
  context: InspectorContext,
  span: number,
  offerIndex: number | null,
): Node[] {
  const segment = context.document.segments[span]!;
  const offer = offerIndex === null ? undefined : segment.offered.joint[offerIndex];
  const reading = offer?.reading ?? segment.reading;
  return [
    el("h2", "", readingInKey(reading)),
    el("p", "insp-place", context.place({ time: segment.start, measure: segment.measure })),
    chordLine(reading),
    el(
      "p",
      "insp-status",
      offer ? otherReadingSentence(segment) : readingStatusSentence(context.document, segment),
    ),
    offer?.detail ? el("p", "insp-status", detailSentence(offer.detail)) : null,
    offer ? null : keyChangeSection(context, span),
    offer ? null : tonicizationSection(context, span),
    offeredSection(context, span, offerIndex),
    segment.key_status?.open ? keySection(context.catalog, segment.key_status) : null,
    rulesSection(context.catalog, offer?.trace ?? segment.trace),
    rankSection(
      offer?.rank_history ?? segment.rank_history,
      segment.measure,
      context.document.slices,
    ),
    offer ? null : droppedSection(segment.pruned_alternatives),
  ].filter((node): node is HTMLElement => node !== null);
}

function keySection(catalog: Catalog, status: KeyStatus): HTMLElement | null {
  const rival = status.rival;
  if (!rival) return null;
  const largest = Math.max(...rival.evidence.map((item) => Math.abs(item.amount)), 1e-6);
  const rows = rival.evidence
    .filter((item) => Math.abs(item.amount) >= 0.005)
    .map((item) => {
      const key = item.amount >= 0 ? status.leading_key : rival.key;
      const value = el("span", "value", `${key} ${Math.abs(item.amount).toFixed(2)}`);
      return ruleDetails(catalog, item.rule, [
        ruleName(item.rule),
        divergingBar(item.amount / largest),
        value,
      ]);
    });
  return section(keyOpenTitle(rival.rivalry), [
    el("p", "", keyOpenSentences(status, rival)),
    el("p", "insp-note", keyEvidenceNote(status.leading_key, rival.key)),
    ...rows,
  ]);
}

function droppedSection(alternatives: PrunedAlternative[]): HTMLElement | null {
  if (alternatives.length === 0) return null;
  const items = alternatives.map((alternative) => {
    const left = alternative.rank_history.find((step) => step.left_beam)?.left_beam;
    return el("li", "", [
      el("b", "", readingInKey(alternative.reading)),
      left ? ` ${droppedWords(left)}` : "",
    ]);
  });
  const summary = el("summary", "", givenUpSummary(alternatives.length));
  return section("Other Roman-numeral readings considered", [
    el("details", "more", [summary, el("ul", "dropped", items)]),
  ]);
}
