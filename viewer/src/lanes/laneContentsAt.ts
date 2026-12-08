import type { AnalysisDocument } from "../analysisDocument";
import { cadenceLane } from "./cadenceLane";
import { keyLane } from "./keyLane";
import type { Lane, LaneBox } from "./lane";
import { otherReadingsLane } from "./otherReadingsLane";
import { phraseLane } from "./phraseLane";
import { readingLane } from "./readingLane";

/** The playhead position that shows the whole piece as finally understood. */
export const END_OF_PIECE = Infinity;

/**
 * Returns the lanes as they stand when the listener has heard the piece up to the playhead.
 * A lane that shows how contested each moment is would be added to this list.
 */
export function laneContentsAt(document: AnalysisDocument, playhead: number): Lane[] {
  const lanes = [
    phraseLane(document),
    cadenceLane(document),
    keyLane(document),
    readingLane(document),
    otherReadingsLane(document),
  ];
  return lanes.map((lane) => ({ ...lane, rows: lane.rows.map((row) => heardBy(row, playhead)) }));
}

/** Keeps the boxes whose music has begun by the playhead and ends them there. */
function heardBy(boxes: LaneBox[], playhead: number): LaneBox[] {
  return boxes
    .filter((box) => (box.mark ?? box.start) < playhead)
    .map((box) => (box.end > playhead ? { ...box, end: playhead } : box));
}
