import type {
  AnalysisDocument,
  JointOffer,
  KeyStatus,
  PrunedAlternative,
} from "../analysisDocument";
import type { Catalog } from "../catalog";
import { el } from "../dom/element";
import type { Selection } from "../selection";
import { detailWords } from "../wording/detailWords";
import { droppedWords } from "../wording/droppedWords";
import { gapWords, isSameReading, readingInKey } from "../wording/readingWords";
import { rivalryTitle, rivalryWords } from "../wording/rivalryWords";
import { otherReadingSentence, readingStatusSentence } from "../wording/statusSentence";
import type { InspectorContext } from "./inspectorContext";
import { divergingBar, section } from "./parts";
import { rankSection } from "./rankSection";
import { ruleDetails, ruleName } from "./ruleDetails";
import { rulesSection } from "./rulesSection";

/** Builds the inspector for a span's reading: its own, or another one offered for the span. */
export function readingInspector(
  context: InspectorContext,
  span: number,
  offerIndex: number | null,
): Node[] {
  const segment = context.document.segments[span]!;
  const offer = offerIndex === null ? undefined : segment.offered.joint[offerIndex];
  const reading = offer?.reading ?? segment.reading;
  const isOpen = !offer && segment.status === "Interpretive";
  return [
    el("h2", "", [readingInKey(reading), isOpen ? el("span", "q", " ?") : null]),
    el("p", "insp-place", context.place({ time: segment.start, measure: segment.measure })),
    el("p", "insp-status", offer ? otherReadingSentence(segment) : readingStatusSentence(segment)),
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
    rankSection(offer?.rank_history ?? segment.rank_history, segment.measure),
    offer ? null : droppedSection(segment.pruned_alternatives),
  ].filter((node): node is HTMLElement => node !== null);
}

function offeredSection(
  context: InspectorContext,
  span: number,
  selected: number | null,
): HTMLElement {
  const { document, select } = context;
  const segment = document.segments[span]!;
  const isOffered = segment.offered.joint.some((offer) =>
    isSameReading(offer.reading, segment.reading),
  );
  const rows = segment.offered.joint.map((offer, index) => {
    const isFinal = isSameReading(offer.reading, segment.reading);
    const target: Selection = { kind: "reading", span, offer: isFinal ? null : index };
    const isSelected = isFinal ? selected === null : selected === index;
    return offerRow(offer, isFinal, isSelected, () => select(target));
  });
  const unoffered = isOffered
    ? null
    : el(
        "p",
        "insp-note",
        `The final reading, ${readingInKey(segment.reading)}, was not among them at that time.`,
      );
  return section(
    "Readings offered here",
    [el("div", "offers", rows), unoffered],
    offeredNote(document),
  );
}

function offeredNote(document: AnalysisDocument): string {
  const lag = document.offer_settings.lag;
  return `As they stood ${lag} quarter notes after the chord began, the strongest first, with how far each stood behind it.`;
}

function offerRow(
  offer: JointOffer,
  isFinal: boolean,
  isSelected: boolean,
  onClick: () => void,
): HTMLElement {
  const row = el(
    "button",
    isSelected ? "offer selected" : "offer",
    [
      el("span", "name", [
        readingInKey(offer.reading),
        isFinal ? el("span", "tag", "final reading") : null,
      ]),
      el("span", "value", gapWords(offer.score_gap)),
    ],
    { type: "button", "aria-pressed": String(isSelected) },
  );
  row.addEventListener("click", onClick);
  return row;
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
  const note = `Rules that favour ${status.leading_key} point right, those that favour ${rival.key} point left.`;
  return section(`Key open: ${rivalryTitle(rival.rivalry)}`, [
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
  return section("Also considered", [el("details", "more", [summary, el("ul", "dropped", items)])]);
}
