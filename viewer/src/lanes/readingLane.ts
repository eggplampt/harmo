import type { AnalysisDocument, Segment } from "../analysisDocument";
import { placeLabel } from "./placeLabel";
import { readingInKey } from "../wording/readingWords";
import type { Lane, LaneBox } from "./lane";

/** Builds the lane of the top reading: one box per span, labelled with its Roman numeral. */
export function readingLane(document: AnalysisDocument): Lane {
  return { id: "reading", name: "Reading", rows: [document.segments.map(readingBox)] };
}

function readingBox(segment: Segment, span: number): LaneBox {
  const uncertain = segment.status === "Interpretive";
  const status = uncertain ? ", open to interpretation" : "";
  return {
    start: segment.start,
    end: segment.end,
    label: segment.reading.figure,
    hint: `${readingInKey(segment.reading)}, ${placeLabel(segment)}${status}`,
    uncertain,
    texture: "plain",
    selection: { kind: "reading", span, offer: null },
  };
}
