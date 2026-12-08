import type { AnalysisDocument, JointOffer, Segment } from "../analysisDocument";
import { detailMark, detailWords } from "../wording/detailWords";
import { gapWords, isSameReading, readingBeside, readingInKey } from "../wording/readingWords";
import type { Lane, LaneBox } from "./lane";

/** An offered reading with its index among the readings offered for its span. */
interface IndexedOffer {
  offer: JointOffer;
  index: number;
}

/**
 * Builds the lane of the other readings offered for each span, the closest in the first row
 * and each further one in the row below.
 */
export function otherReadingsLane(document: AnalysisDocument): Lane {
  const margin = document.offer_settings.margin;
  const columns = document.segments.map((segment, span) =>
    otherOffers(segment).map((other) => otherBox(segment, span, other, margin)),
  );
  const depth = Math.max(1, ...columns.map((column) => column.length));
  const rows = Array.from({ length: depth }, (_, row) =>
    columns.flatMap((column) => column[row] ?? []),
  );
  return { id: "others", name: "Other readings", rows };
}

/** Returns the offered readings that differ from the span's own, closest first. */
export function otherOffers(segment: Segment): IndexedOffer[] {
  return segment.offered.joint
    .map((offer, index) => ({ offer, index }))
    .filter(({ offer }) => !isSameReading(offer.reading, segment.reading));
}

function otherBox(segment: Segment, span: number, other: IndexedOffer, margin: number): LaneBox {
  const { offer, index } = other;
  const detail = offer.detail ?? undefined;
  const name = readingBeside(offer.reading, segment.reading.key);
  return {
    start: segment.start,
    end: segment.end,
    label: detail ? `${detailMark(detail)} ${name}` : name,
    hint: [
      readingInKey(offer.reading),
      gapWords(offer.score_gap),
      ...(detail ? [detailWords(detail)] : []),
    ].join(", "),
    uncertain: false,
    texture: detail ? "dashed" : "plain",
    closeness: Math.max(0, Math.min(1, 1 - offer.score_gap / margin)),
    selection: { kind: "reading", span, offer: index },
  };
}
