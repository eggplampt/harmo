import { type Selection, selectionKey } from "../selection";
import type { Lane, LaneBox } from "./lane";

export type Direction = "left" | "right" | "up" | "down";

/**
 * Returns the selection that an arrow key moves to from the current one, if there is one.
 * The chords are passed over: each shows a reading that the Roman numerals also show.
 */
export function neighbourSelection(
  lanes: Lane[],
  current: Selection,
  direction: Direction,
): Selection | undefined {
  const rows = lanes
    .filter((lane) => lane.id !== "chords")
    .flatMap((lane) => lane.rows)
    .map((row) => row.filter((box) => box.selection));
  const key = selectionKey(current);
  const rowIndex = rows.findLastIndex((row) => row.some((box) => isSelected(box, key)));
  const row = rows[rowIndex];
  if (!row) return undefined;
  const boxIndex = row.findIndex((box) => isSelected(box, key));
  if (direction === "left") return row[boxIndex - 1]?.selection;
  if (direction === "right") return row[boxIndex + 1]?.selection;
  const candidates =
    direction === "up" ? rows.slice(0, rowIndex).reverse() : rows.slice(rowIndex + 1);
  return boxAcross(candidates, row[boxIndex]!, key)?.selection;
}

function isSelected(box: LaneBox, key: string): boolean {
  return box.selection !== undefined && selectionKey(box.selection) === key;
}

/** Finds, in the nearest row that has one, the box sounding where another box starts. */
function boxAcross(rows: LaneBox[][], from: LaneBox, key: string): LaneBox | undefined {
  const time = from.mark ?? from.start;
  for (const row of rows) {
    const found = row.find((box) => box.start <= time && time < box.end && !isSelected(box, key));
    if (found) return found;
  }
  return undefined;
}
