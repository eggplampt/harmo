import { el } from "../dom/element";
import type { Lane } from "../lanes/lane";
import type { Selection } from "../selection";
import type { TimeAxis } from "../timeAxis";
import { laneView } from "./laneView";

/** The strip's parts: the scrolling element, the place for the score, and the place for the lanes. */
export interface Strip {
  scroller: HTMLElement;
  scoreHost: HTMLElement;
  lanesHost: HTMLElement;
  highlight: HTMLElement;
}

/** Builds the strip: the score as one system with the lanes under it, scrolling sideways together. */
export function stripView(): Strip {
  const scoreHost = el("div", "score-host");
  const scoreLane = el("div", "lane lane-score", [el("div", "lane-name", "Score"), scoreHost]);
  const lanesHost = el("div", "lanes");
  const highlight = el("div", "highlight", [], { hidden: "" });
  const content = el("div", "strip-content", [highlight, scoreLane, lanesHost]);
  const scroller = el("div", "strip", [content], {
    tabindex: "0",
    role: "group",
    "aria-label": "Score and analysis",
  });
  return { scroller, scoreHost, lanesHost, highlight };
}

/** Redraws the lanes on an axis. */
export function fillLanes(
  strip: Strip,
  lanes: Lane[],
  axis: TimeAxis,
  onSelect: (selection: Selection) => void,
): void {
  strip.lanesHost.replaceChildren(...lanes.map((lane) => laneView(lane, axis, onSelect)));
}

/** Returns the width of the column of lane names, which the axis starts after. */
export function gutterWidth(strip: Strip): number {
  return strip.scroller.querySelector<HTMLElement>(".lane-name")?.offsetWidth ?? 0;
}

/** Shades a stretch of the strip through the score and all lanes, or clears the shading. */
export function placeHighlight(strip: Strip, range: { left: number; right: number } | null): void {
  strip.highlight.hidden = range === null;
  if (!range) return;
  strip.highlight.style.left = `${gutterWidth(strip) + range.left}px`;
  strip.highlight.style.width = `${range.right - range.left}px`;
}

/** Scrolls the least distance that brings a stretch of the axis fully into view. */
export function revealRange(strip: Strip, range: { left: number; right: number }): void {
  const { scroller } = strip;
  const visible = scroller.clientWidth - gutterWidth(strip);
  const margin = Math.min(80, visible / 4);
  if (range.left - margin < scroller.scrollLeft) scroller.scrollLeft = range.left - margin;
  else if (range.right + margin > scroller.scrollLeft + visible)
    scroller.scrollLeft = range.right + margin - visible;
}
