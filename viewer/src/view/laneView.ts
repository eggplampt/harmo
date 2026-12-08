import { el } from "../dom/element";
import type { Lane, LaneBox } from "../lanes/lane";
import { type Selection, selectionKey } from "../selection";
import { type TimeAxis, xAtTime } from "../timeAxis";

/** The gap left between neighbouring boxes, in pixels. */
const BOX_GAP = 2;

/** Builds a lane: its name, which stays in view, and its rows of boxes placed on the axis. */
export function laneView(
  lane: Lane,
  axis: TimeAxis,
  onSelect: (selection: Selection) => void,
): HTMLElement {
  const shownRows = lane.rows.filter((row, index) => index === 0 || row.length > 0);
  const rows = shownRows.map((row) =>
    el(
      "div",
      "lane-row",
      row.map((box) => boxView(box, axis, onSelect)),
    ),
  );
  const body = el("div", "lane-rows", rows, { style: `width:${axis.width}px` });
  return el("div", `lane lane-${lane.id}`, [el("div", "lane-name", lane.name), body]);
}

function boxView(
  box: LaneBox,
  axis: TimeAxis,
  onSelect: (selection: Selection) => void,
): HTMLElement {
  const left = xAtTime(axis, box.start);
  const width = Math.max(1, xAtTime(axis, box.end) - left - BOX_GAP);
  const element = el(
    box.selection ? "button" : "div",
    boxClass(box),
    boxChildren(box, axis, left),
    {
      style: boxStyle(box, left, width),
      title: box.hint,
      "data-start": String(box.start),
      "data-end": String(box.end),
    },
  );
  const selection = box.selection;
  if (selection) makeSelectable(element, selection, onSelect);
  return element;
}

function boxClass(box: LaneBox): string {
  return ["box", `box-${box.texture}`, box.uncertain ? "box-uncertain" : ""]
    .filter(Boolean)
    .join(" ");
}

function boxStyle(box: LaneBox, left: number, width: number): string {
  const closeness = box.closeness === undefined ? "" : `--closeness:${box.closeness.toFixed(2)};`;
  return `left:${left.toFixed(1)}px;width:${width.toFixed(1)}px;${closeness}`;
}

function boxChildren(box: LaneBox, axis: TimeAxis, left: number): (Node | null)[] {
  const mark = box.mark === undefined ? null : markView(xAtTime(axis, box.mark) - left, box.mark);
  const question = box.uncertain
    ? el("span", "q", "?", { "aria-label": "open to interpretation" })
    : null;
  return [mark, el("span", "box-label", box.label), question];
}

function markView(offset: number, time: number): HTMLElement {
  return el("i", "box-mark", [], {
    style: `left:${offset.toFixed(1)}px`,
    "data-time": String(time),
  });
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
