import type { AnalysisDocument, HeldSegment, JointOffer, Segment } from "../analysisDocument";
import type { Selection } from "../selection";
import { detailWords } from "../wording/detailWords";
import { isSameReading, readingBeside, readingInKey } from "../wording/readingWords";
import type { LaneBox } from "./lane";

/** The gap up to which a reading counts as level with the best one. */
const LEVEL_GAP = 0.1;

/** What the hover text of every reading in a block adds. */
export const OPEN_NOTE = " (open to interpretation: these readings are close)";

/** The reading at the top of a stack, with what selecting it shows. */
export interface StackTop {
  segment: HeldSegment;
  selection: Selection;
  hint: string;
  revised?: boolean;
}

/** An offered reading with its index among the readings offered for its span. */
export interface IndexedOffer {
  offer: JointOffer;
  index: number;
}

/** Returns the readings offered for a span that differ from a given one, best first. */
export function offersBeside(span: Segment, top: HeldSegment): IndexedOffer[] {
  return span.offered.joint
    .map((offer, index) => ({ offer, index }))
    .filter(({ offer }) => !isSameReading(offer.reading, top.reading));
}

/**
 * Reports whether an offered reading keeps a span open to interpretation, as the engine decides it:
 * it is held at the same level of detail and lies within the interpretive margin of the strongest reading.
 */
export function keepsOpen(document: AnalysisDocument, offer: JointOffer): boolean {
  return !offer.detail && offer.score_gap <= document.offer_settings.interpretive_margin;
}

/**
 * Builds the boxes of the readings offered under a span's top reading, one per row from the first row down:
 * first those that keep the span open, which join the top reading in one block, then the rest.
 */
export function boxesUnder(
  document: AnalysisDocument,
  span: Segment,
  spanIndex: number,
  top: HeldSegment,
): LaneBox[] {
  const others = offersBeside(span, top);
  const topGap =
    span.offered.joint.find((offer) => isSameReading(offer.reading, top.reading))?.score_gap ?? 0;
  const canJoin = top.start === span.start && top.end === span.end;
  const joined = canJoin ? others.filter(({ offer }) => keepsOpen(document, offer)) : [];
  const apart = others.filter((other) => !joined.includes(other));
  const box = (other: IndexedOffer, isJoined: boolean): LaneBox => {
    const behind = Math.max(0, other.offer.score_gap - topGap);
    const isClose = isJoined || keepsOpen(document, other.offer);
    return {
      start: span.start,
      end: span.end,
      label: readingBeside(other.offer.reading, top.reading.key),
      hint: `${offerHint(other.offer, behind)}${isJoined ? OPEN_NOTE : ""}`,
      uncertain: false,
      texture: other.offer.detail ? "dashed" : "plain",
      strength: behind <= LEVEL_GAP && isClose ? "level" : isClose ? "close" : "far",
      block: isJoined ? (other === joined.at(-1) ? "last" : "middle") : undefined,
      selection: { kind: "reading", span: spanIndex, offer: other.index },
      reading: other.offer.reading,
    };
  };
  return [...joined.map((other) => box(other, true)), ...apart.map((other) => box(other, false))];
}

function offerHint(offer: JointOffer, behind: number): string {
  const standing =
    behind <= LEVEL_GAP
      ? "level with the best reading"
      : `${behind.toFixed(1)} behind the best reading`;
  const detail = offer.detail ? [detailWords(offer.detail)] : [];
  return [readingInKey(offer.reading), standing, ...detail].join(", ");
}

/** Builds the box of the reading at the top of a stack: open when readings under it keep it open. */
export function topBox(top: StackTop, isOpen: boolean, isJoined: boolean): LaneBox {
  return {
    start: top.segment.start,
    end: top.segment.end,
    label: top.segment.reading.figure,
    hint: isOpen && isJoined ? `${top.hint}${OPEN_NOTE}` : top.hint,
    uncertain: isOpen,
    texture: "plain",
    strength: "level",
    block: isOpen ? (isJoined ? "first" : "only") : undefined,
    revised: top.revised,
    selection: top.selection,
    reading: top.segment.reading,
  };
}
