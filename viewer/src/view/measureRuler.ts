import { el } from "../dom/element";
import type { ScoreOutline } from "../scoreOutline";
import { type TimeAxis, xAtTime } from "../timeAxis";

/** Builds a ruler of bar lines and measure numbers, which stands in for the score when it cannot be drawn. */
export function measureRuler(outline: ScoreOutline | undefined, axis: TimeAxis): HTMLElement {
  const bars = (outline?.measures ?? []).map((measure) => {
    const style = `left:${xAtTime(axis, measure.start).toFixed(1)}px`;
    return el("span", "ruler-bar", measure.number, { style, "data-time": String(measure.start) });
  });
  return el("div", "ruler", bars, { style: `width:${axis.width}px` });
}
