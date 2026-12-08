import type { AnalysisDocument, JointOffer } from "../analysisDocument";
import { el } from "../dom/element";
import type { Selection } from "../selection";
import { chordSymbol } from "../wording/chordSymbol";
import { gapWords, isSameReading, readingInKey } from "../wording/readingWords";
import type { InspectorContext } from "./inspectorContext";
import { section } from "./parts";

/** Lists the Roman-numeral readings offered for a span, the strongest first, with the selected one marked. */
export function offeredSection(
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
    "Roman-numeral readings offered here",
    [el("div", "offers", rows), unoffered],
    offeredNote(document),
  );
}

function offeredNote(document: AnalysisDocument): string {
  const lag = document.offer_settings.lag;
  return `As they stood ${lag} quarter notes after the chord began, the strongest first, each with its chord and how far it stood behind.`;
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
        offer.reading.root === undefined
          ? null
          : el("span", "offer-chord", chordSymbol(offer.reading)),
        isFinal ? el("span", "tag", "final reading") : null,
      ]),
      el("span", "value", gapWords(offer.score_gap)),
    ],
    { type: "button", "aria-pressed": String(isSelected) },
  );
  row.addEventListener("click", onClick);
  return row;
}
