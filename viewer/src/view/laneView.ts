import { el } from "../dom/element";
import type { Lane, LaneBox } from "../lanes/lane";
import { type Selection, selectionKey } from "../selection";
import type { TimeAxis } from "../timeAxis";
import { newBox, placeBox, removeBox, roomAfter } from "./boxView";

/** What drawing a lane's boxes needs. */
export interface LaneDrawing {
  axis: TimeAxis;
  onSelect: (selection: Selection) => void;
  /** Boxes that appear before this time replace what was shown there, and flash briefly. */
  flashBefore?: number;
}

/** The smallest share of its size to which the type of a reading in a block shrinks before it is cut short. */
const SMALLEST_TYPE = 0.78;

/** The boxes drawn in each row of each lane, by what they show. */
const drawnBoxes = new WeakMap<HTMLElement, Map<string, HTMLElement>>();

/** Builds an empty lane: its name, which stays in view, and the place for its rows. */
export function laneView(lane: Lane): HTMLElement {
  const name = el("div", "lane-name", [
    lane.name,
    lane.note ? el("span", "lane-note", lane.note) : null,
  ]);
  return el("div", `lane lane-${lane.id}`, [name, el("div", "lane-rows")]);
}

/** Brings a lane's rows up to date, touching only the boxes that changed. */
export function updateLane(element: HTMLElement, lane: Lane, drawing: LaneDrawing): void {
  const body = element.querySelector<HTMLElement>(".lane-rows")!;
  const note = element.querySelector<HTMLElement>(".lane-note");
  if (note && lane.note && note.textContent !== lane.note) note.textContent = lane.note;
  body.style.width = `${drawing.axis.width}px`;
  while (body.children.length < lane.rows.length) body.append(el("div", "lane-row"));
  [...body.children].forEach((row, index) => {
    const boxes = lane.rows[index] ?? [];
    row.classList.toggle("row-nested", index === lane.nestedRow);
    row.classList.toggle("row-around", index + 1 === lane.nestedRow);
    (row as HTMLElement).hidden = index > 0 && boxes.length === 0;
    updateRow(row as HTMLElement, boxes, drawing);
  });
}

function updateRow(row: HTMLElement, boxes: LaneBox[], drawing: LaneDrawing): void {
  const before = drawnBoxes.get(row) ?? new Map<string, HTMLElement>();
  const after = new Map<string, HTMLElement>();
  const refit: HTMLElement[] = [];
  for (const box of boxes) {
    const key = boxKey(box);
    const element = before.get(key) ?? newBox(row, box, drawing);
    const width = placeBox(element, box, drawing.axis, roomAfter(box, boxes, drawing.axis));
    if (box.block && element.dataset.fitted !== width) refit.push(element);
    element.dataset.fitted = width;
    after.set(key, element);
  }
  fitLabels(refit);
  for (const [key, element] of before) if (!after.has(key)) removeBox(element);
  keepInOrder(row, [...after.values()]);
  drawnBoxes.set(row, after);
}

/**
 * Puts a row's boxes in the order of its labels, so that the page reads the same wherever the playhead came from.
 * A box that is new is drawn last, and one that comes back after it was taken away would otherwise follow the rest.
 */
function keepInOrder(row: HTMLElement, elements: HTMLElement[]): void {
  const wanted = new Set<Element>(elements);
  const drawn = [...row.children].filter((child) => wanted.has(child));
  if (drawn.every((child, index) => child === elements[index])) return;
  for (const element of elements) row.append(element);
}

/** Names what a box shows. Its end is left out, so a chord that only grows keeps its box. */
function boxKey(box: LaneBox): string {
  const selection = box.selection ? selectionKey(box.selection) : "";
  const look = [
    box.texture,
    box.strength,
    box.block,
    box.revised,
    box.ghost,
    box.uncertain,
    box.open,
    box.look,
  ].join(",");
  return `${box.start}|${box.label}|${look}|${selection}`;
}

/**
 * Shrinks the type of labels that do not fit their boxes, down to a limit.
 * It measures every label before it changes any, so the page is laid out once.
 */
function fitLabels(elements: HTMLElement[]): void {
  const labels = elements.map((element) => element.querySelector<HTMLElement>(".box-label")!);
  for (const label of labels) label.style.fontSize = "";
  const scales = labels.map((label) => label.clientWidth / Math.max(1, label.scrollWidth));
  labels.forEach((label, index) => {
    const scale = Math.max(SMALLEST_TYPE, scales[index]!);
    if (scale < 1) label.style.fontSize = `${(scale * 100).toFixed(0)}%`;
  });
}
