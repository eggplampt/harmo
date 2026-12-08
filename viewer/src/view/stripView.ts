import { el } from "../dom/element";
import type { Lane } from "../lanes/lane";
import { type LaneDrawing, laneView, updateLane } from "./laneView";

/** The strip's parts: the scrolling element, the place for the score, the lanes, and the overlays. */
export interface Strip {
  scroller: HTMLElement;
  scoreHost: HTMLElement;
  lanesHost: HTMLElement;
  highlight: HTMLElement;
  playhead: HTMLElement;
  unheard: HTMLElement;
}

/** A stretch of the axis, in pixels. */
export interface Range {
  left: number;
  right: number;
}

/** Builds the strip: the score as one system with the lanes under it, scrolling sideways together. */
export function stripView(): Strip {
  const scoreHost = el("div", "score-host");
  const scoreLane = el("div", "lane lane-score", [el("div", "lane-name", "Score"), scoreHost]);
  const lanesHost = el("div", "lanes");
  const highlight = el("div", "highlight", [], { hidden: "" });
  const unheard = el("div", "unheard", [], { hidden: "" });
  const playhead = el("div", "playhead", [], { hidden: "" });
  const content = el("div", "strip-content", [highlight, scoreLane, lanesHost, unheard, playhead]);
  const scroller = el("div", "strip", [content], {
    tabindex: "0",
    role: "group",
    "aria-label": "Score and analysis",
  });
  return { scroller, scoreHost, lanesHost, highlight, playhead, unheard };
}

/** Brings the lanes up to date, building them the first time. */
export function fillLanes(strip: Strip, lanes: Lane[], drawing: LaneDrawing): void {
  if (strip.lanesHost.children.length !== lanes.length)
    strip.lanesHost.replaceChildren(...lanes.map(laneView));
  lanes.forEach((lane, index) =>
    updateLane(strip.lanesHost.children[index] as HTMLElement, lane, drawing),
  );
}

/** Returns the width of the column of lane names, which the axis starts after. */
export function gutterWidth(strip: Strip): number {
  return strip.scroller.querySelector<HTMLElement>(".lane-name")?.offsetWidth ?? 0;
}

/** Shades a stretch of the strip through the score and all lanes, or clears the shading. */
export function placeHighlight(strip: Strip, range: Range | null): void {
  strip.highlight.hidden = range === null;
  if (!range) return;
  strip.highlight.style.left = `${gutterWidth(strip) + range.left}px`;
  strip.highlight.style.width = `${range.right - range.left}px`;
}

/** Draws the playhead at a position and dims the music from another position on, or hides both. */
export function placePlayhead(
  strip: Strip,
  at: { line: number; unheardFrom: number | null } | null,
): void {
  strip.playhead.hidden = at === null;
  strip.unheard.hidden = at === null || at.unheardFrom === null;
  if (!at) return;
  const gutter = gutterWidth(strip);
  strip.playhead.style.left = `${gutter + at.line}px`;
  if (at.unheardFrom !== null) strip.unheard.style.left = `${gutter + at.unheardFrom}px`;
}

/** Scrolls the least distance that brings a stretch of the axis fully into view. */
export function revealRange(strip: Strip, range: Range): void {
  const { scroller } = strip;
  const visible = scroller.clientWidth - gutterWidth(strip);
  const margin = Math.min(80, visible / 4);
  if (range.left - margin < scroller.scrollLeft) scroller.scrollLeft = range.left - margin;
  else if (range.right + margin > scroller.scrollLeft + visible)
    scroller.scrollLeft = range.right + margin - visible;
}
