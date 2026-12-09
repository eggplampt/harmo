import type { ChordOffer, JointOffer, Offered, Reading } from "../analysisDocument";
import { el } from "../dom/element";
import { beatFigures } from "../lanes/numeralStack";
import { chordSymbol } from "../wording/chordSymbol";
import { offeredNote } from "../wording/countSentences";
import { gapWords, isSameReading, readingInKey } from "../wording/readingWords";
import { section } from "./parts";

/** One of the readings listed for a place: the top one, another by its index, or a figure heard at the beat. */
export type OfferedChoice = { offer: number | null } | { beat: number };

/** What the list of readings offered at a place shows, and what choosing one does. */
export interface OfferedView {
  offered: Offered;
  /** The reading at the top of the stack here, with what the list calls it, such as "ranked first". */
  top: Reading;
  topTag: string;
  selected: OfferedChoice;
  /** How long after the chord began the readings were taken, in quarter notes. */
  lag: number;
  choose(choice: OfferedChoice): void;
}

/**
 * Lists the Roman-numeral readings offered at a place, the strongest first, with the selected one marked,
 * and after them the figure heard at the beat.
 */
export function offeredSection(view: OfferedView): HTMLElement {
  const { offered, top, selected } = view;
  const isOffered = offered.joint.some((offer) => isSameReading(offer.reading, top));
  const rows = offered.joint.map((offer, index) => {
    const isTop = isSameReading(offer.reading, top);
    const choice = { offer: isTop ? null : index };
    const isSelected = "offer" in selected && selected.offer === choice.offer;
    return offerRow(offer, isTop ? view.topTag : "", isSelected, () => view.choose(choice));
  });
  const beats = beatFigures(offered)
    .filter(({ chord }) => !isSameReading(chord.heard_as!, top))
    .map(({ chord, index }) => {
      const isSelected = "beat" in selected && selected.beat === index;
      return beatRow(chord, isSelected, () => view.choose({ beat: index }));
    });
  const unoffered = isOffered
    ? null
    : el(
        "p",
        "insp-note",
        `The reading ${view.topTag}, ${readingInKey(top)}, was not among them at that time.`,
      );
  return section(
    "Roman-numeral readings offered here",
    [el("div", "offers", [...rows, ...beats]), unoffered],
    offeredNote(view.lag),
  );
}

function offerRow(
  offer: JointOffer,
  tag: string,
  isSelected: boolean,
  onClick: () => void,
): HTMLElement {
  return rowButton(offer.reading, tag, gapWords(offer.score_gap), isSelected, onClick);
}

function beatRow(chord: ChordOffer, isSelected: boolean, onClick: () => void): HTMLElement {
  return rowButton(chord.heard_as!, "heard at the beat", "", isSelected, onClick);
}

function rowButton(
  reading: Reading,
  tag: string,
  value: string,
  isSelected: boolean,
  onClick: () => void,
): HTMLElement {
  const row = el(
    "button",
    isSelected ? "offer selected" : "offer",
    [
      el("span", "name", [
        readingInKey(reading),
        reading.root === undefined ? null : el("span", "offer-chord", chordSymbol(reading)),
        tag ? el("span", "tag", tag) : null,
      ]),
      el("span", "value", value),
    ],
    { type: "button", "aria-pressed": String(isSelected) },
  );
  row.addEventListener("click", onClick);
  return row;
}
