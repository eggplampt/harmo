import type { LabelNeed } from "../score/scoreAnchors";
import type { Lane } from "./lane";

/** The width of a typical letter of a reading in a block at the smallest type it is shown in, in pixels. */
const LETTER_WIDTH = 7.2;

/** The room a box keeps around its label, in pixels. */
const BOX_ROOM = 14;

/** The letters a reading gains when the listener holds another key there and its own key is named. */
const KEY_PREFIX = 3;

/**
 * Lists the room that the readings joined in blocks need to be read in full.
 * These are the readings a span is open between, so they matter most.
 */
export function blockLabelNeeds(lanes: Lane[]): LabelNeed[] {
  const boxes = lanes.find((lane) => lane.id === "numerals")?.rows.flat() ?? [];
  return boxes
    .filter((box) => box.block)
    .map((box) => {
      const letters = box.label.length + (box.label.includes(":") ? 0 : KEY_PREFIX);
      return { start: box.start, end: box.end, width: letters * LETTER_WIDTH + BOX_ROOM };
    });
}
