import type { Selection } from "../selection";

/** A labelled stretch of music in a lane. Times are in quarter notes from the start of the piece. */
export interface LaneBox {
  start: number;
  end: number;
  label: string;
  /** The label in full, shown on hover and wherever the label is cut short. */
  hint: string;
  /** True when the label is open to interpretation; the view adds a "?" to it. */
  uncertain: boolean;
  texture: "plain" | "hatched" | "dashed";
  /** From 1, as strong as the strongest reading, down to 0 at the edge of what is offered. */
  closeness?: number;
  /** The time inside the box that the label is about, such as a cadence's arrival. */
  mark?: number;
  selection?: Selection;
}

export type LaneId = "phrases" | "cadences" | "key" | "reading" | "others";

/** A named layer of the analysis, drawn as one or more rows of boxes under the score. */
export interface Lane {
  id: LaneId;
  name: string;
  rows: LaneBox[][];
}

/** Places boxes in as few rows as possible so that none overlap, keeping time order within a row. */
export function packRows(boxes: LaneBox[]): LaneBox[][] {
  const rows: LaneBox[][] = [];
  for (const box of [...boxes].sort((a, b) => a.start - b.start)) {
    const row = rows.find((candidate) => candidate.at(-1)!.end <= box.start);
    if (row) row.push(box);
    else rows.push([box]);
  }
  return rows.length > 0 ? rows : [[]];
}

/** Joins neighbouring boxes that carry the same label into one. */
export function mergeAdjacent(boxes: LaneBox[]): LaneBox[] {
  const merged: LaneBox[] = [];
  for (const box of boxes) {
    const last = merged.at(-1);
    if (last && last.label === box.label && last.end >= box.start) last.end = box.end;
    else merged.push({ ...box });
  }
  return merged;
}
