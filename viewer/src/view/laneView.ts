import { el } from "../dom/element";
import type { Lane, LaneBox } from "../lanes/lane";
import { type Selection, selectionKey } from "../selection";
import { type TimeAxis, xAtTime } from "../timeAxis";

/** The gap left between neighbouring boxes, in pixels. */
const BOX_GAP = 2;

/** What drawing a lane's boxes needs. */
export interface LaneDrawing {
  axis: TimeAxis;
  onSelect: (selection: Selection) => void;
  /** Boxes that appear before this time replace what was shown there, and flash briefly. */
  flashBefore?: number;
}

/** The tab on the corner of each box that is open to interpretation. */
const tabs = new WeakMap<HTMLElement, HTMLElement>();

/** How far a tab reaches inside its box from the box's right edge, in pixels. */
const TAB_INSET = 9;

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
  body.style.width = `${drawing.axis.width}px`;
  while (body.children.length < lane.rows.length) body.append(el("div", "lane-row"));
  [...body.children].forEach((row, index) => {
    const boxes = lane.rows[index] ?? [];
    (row as HTMLElement).hidden = index > 0 && boxes.length === 0;
    updateRow(row as HTMLElement, boxes, drawing);
  });
}

function updateRow(row: HTMLElement, boxes: LaneBox[], drawing: LaneDrawing): void {
  const before = drawnBoxes.get(row) ?? new Map<string, HTMLElement>();
  const after = new Map<string, HTMLElement>();
  for (const box of boxes) {
    const key = boxKey(box);
    const element = before.get(key) ?? newBox(row, box, drawing);
    placeBox(element, box, drawing.axis);
    after.set(key, element);
  }
  for (const [key, element] of before) if (!after.has(key)) removeBox(element);
  drawnBoxes.set(row, after);
}

function removeBox(element: HTMLElement): void {
  tabs.get(element)?.remove();
  element.remove();
}

/** Names what a box shows. Its end is left out, so a chord that only grows keeps its box. */
function boxKey(box: LaneBox): string {
  const selection = box.selection ? selectionKey(box.selection) : "";
  const look = [box.texture, box.strength, box.block, box.revised, box.ghost, box.uncertain].join(
    ",",
  );
  return `${box.start}|${box.label}|${look}|${selection}`;
}

function newBox(row: HTMLElement, box: LaneBox, drawing: LaneDrawing): HTMLElement {
  const mark =
    box.mark === undefined ? null : el("i", "box-mark", [], { "data-time": String(box.mark) });
  const tag = box.selection ? "button" : "div";
  const element = el(tag, boxClass(box, drawing), [mark, el("span", "box-label", box.label)]);
  element.dataset.start = String(box.start);
  if (box.selection) makeSelectable(element, box.selection, drawing.onSelect);
  row.append(element);
  if (needsTab(box)) tabs.set(element, openTab(row, element));
  return element;
}

/**
 * Reports whether a box that is open to interpretation needs a mark of its own.
 * Readings joined in one block show it by their form, so only a box that stands alone needs one.
 */
function needsTab(box: LaneBox): boolean {
  return box.uncertain && (box.block === undefined || box.block === "only");
}

/**
 * Builds the mark of a box that is open to interpretation: a tab on the corner of its outline,
 * which belongs to the box as a whole and takes no room from its label.
 */
function openTab(row: HTMLElement, element: HTMLElement): HTMLElement {
  const words = "Open to interpretation";
  const tab = el("span", "q-tab", "?", { title: words, role: "img", "aria-label": words });
  tab.addEventListener("click", () => element.click());
  row.append(tab);
  return tab;
}

function placeBox(element: HTMLElement, box: LaneBox, axis: TimeAxis): void {
  const left = xAtTime(axis, box.start);
  const width = Math.max(1, xAtTime(axis, box.end) - left - BOX_GAP);
  element.style.left = `${left.toFixed(1)}px`;
  element.style.width = `${width.toFixed(1)}px`;
  element.title = box.hint;
  const tab = tabs.get(element);
  if (tab) tab.style.left = `${(left + width - TAB_INSET).toFixed(1)}px`;
  element.dataset.end = String(box.end);
  const mark = element.querySelector<HTMLElement>(":scope > .box-mark");
  if (mark && box.mark !== undefined)
    mark.style.left = `${(xAtTime(axis, box.mark) - left).toFixed(1)}px`;
}

function boxClass(box: LaneBox, drawing: LaneDrawing): string {
  const flashes = drawing.flashBefore !== undefined && box.start < drawing.flashBefore;
  return [
    "box",
    `box-${box.texture}`,
    box.uncertain && "box-uncertain",
    box.strength && `box-${box.strength}`,
    box.block && `block block-${box.block}`,
    box.revised && "box-revised",
    box.ghost && "box-ghost",
    flashes && "box-flash",
  ]
    .filter(Boolean)
    .join(" ");
}

function makeSelectable(
  element: HTMLElement,
  selection: Selection,
  onSelect: (selection: Selection) => void,
): void {
  element.setAttribute("type", "button");
  element.setAttribute("tabindex", "-1");
  element.dataset.key = selectionKey(selection);
  element.addEventListener("click", () => onSelect(selection));
}
