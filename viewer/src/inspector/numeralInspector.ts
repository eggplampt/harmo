import type { KeyStatus, PrunedAlternative } from "../analysisDocument";
import type { Catalog } from "../catalog";
import { el } from "../dom/element";
import { detailWords } from "../wording/detailWords";
import { droppedWords } from "../wording/droppedWords";
import { readingInKey } from "../wording/readingWords";
import { rivalryTitle, rivalryWords } from "../wording/rivalryWords";
import { otherReadingSentence, readingStatusSentence } from "../wording/statusSentence";
import type { InspectorContext } from "./inspectorContext";
import { chordLine, divergingBar, section } from "./parts";
import { rankSection } from "./rankSection";
import { ruleDetails, ruleName } from "./ruleDetails";
import { rulesSection } from "./rulesSection";
import { offeredSection } from "./offeredSection";

/** Builds the inspector for a Roman-numeral reading of a span: the top reading's, or another one offered for the span. */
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
    offer?.detail
      ? el(
          "p",
          "insp-status",
          `This reading is ${detailWords(offer.detail)}: ${offer.detail.role}.`,
        )
      : null,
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
  const sentence = `${readingInKey(status.leading_reading)}, or ${readingInKey(rival.reading)}: ${rival.score_gap.toFixed(1)} apart since m. ${rival.parted_measure}. This is a ${rivalryWords(rival.rivalry)}.`;
  const note = `Rules that favour the reading in ${status.leading_key} point right, those that favour the reading in ${rival.key} point left.`;
  return section(`Key reading open: ${rivalryTitle(rival.rivalry)}`, [
    el("p", "", sentence),
    el("p", "insp-note", note),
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
  const summary = el("summary", "", `${alternatives.length} readings considered here and given up`);
  return section("Other Roman-numeral readings considered", [
    el("details", "more", [summary, el("ul", "dropped", items)]),
  ]);
}
