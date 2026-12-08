import type { ScoreOutline } from "../scoreOutline";
import { type TimeAxis, xAtTime } from "../timeAxis";
import {
  DEFAULT_SPACING,
  type EngravedScore,
  type ScoreFile,
  engraveScore,
  loadScore,
} from "./engraveScore";
import { type LabelNeed, widestRooms } from "./labelRoom";
import { roomMarks } from "./roomMarks";
import { entryTimes, limitedSpacing, scoreAnchors, spacingForLabels } from "./scoreAnchors";
import type { VerovioToolkit } from "./verovio";

/** What drawing the score needs to know about the piece. */
export interface ScoreContext {
  outline?: ScoreOutline;
  end: number;
  spanDurations: number[];
  /** The labels that should be readable in full. */
  labelNeeds: LabelNeed[];
}

/** A score drawn into the page, with the axis that maps time to its notes. */
export interface DrawnScore {
  axis: TimeAxis;
  engraved: EngravedScore;
}

/** The distance by which a box starts before the left edge of its notes. */
const LEAD = 3;

/**
 * Draws the score into a host element. The music is widened as a whole until a typical chord has room for its label,
 * and then wherever a label still needs more room than its chord takes.
 */
export function drawScore(
  host: HTMLElement,
  toolkit: VerovioToolkit,
  file: ScoreFile,
  context: ScoreContext,
): DrawnScore {
  loadScore(toolkit, file);
  const first = place(host, engraveScore(toolkit, DEFAULT_SPACING), context);
  const pixelsPerQuarter =
    (xAtTime(first.axis, context.end) - xAtTime(first.axis, 0)) / context.end;
  const typical = spacingForLabels(context.spanDurations, pixelsPerQuarter, DEFAULT_SPACING);
  const spacing = limitedSpacing(typical, DEFAULT_SPACING);
  const times = entryTimes(first.engraved.timemap, measureStarts(context));
  const marks = roomMarks(first.engraved.timemap, times, widestRooms(context.labelNeeds));
  if (spacing < DEFAULT_SPACING * 1.1 && marks.length === 0) return first;
  return place(host, engraveScore(toolkit, spacing, marks), context);
}

function measureStarts(context: ScoreContext): number[] {
  return context.outline?.measures.map((measure) => measure.start) ?? [];
}

function place(host: HTMLElement, engraved: EngravedScore, context: ScoreContext): DrawnScore {
  host.innerHTML = engraved.svg;
  const origin = host.getBoundingClientRect().left;
  const leftOf = (element: Element | null) => element?.getBoundingClientRect().left;
  const positionOf = (id: string) => {
    const element = host.querySelector(`#${CSS.escape(id)}`);
    const left = leftOf(element?.querySelector(".notehead") ?? element);
    return left === undefined ? undefined : left - origin - LEAD;
  };
  const anchors = scoreAnchors(engraved.timemap, positionOf, measureStarts(context));
  const width = host.firstElementChild?.getBoundingClientRect().width ?? 0;
  const lastMeasure = [...host.querySelectorAll(".measure")].at(-1)?.getBoundingClientRect();
  const end = { time: context.end, x: lastMeasure ? lastMeasure.right - origin : width };
  return {
    axis: { anchors: [...anchors.filter((anchor) => anchor.time < context.end), end], width },
    engraved,
  };
}
