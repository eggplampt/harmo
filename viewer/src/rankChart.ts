import type { LeftBeam, RankStep } from "./analysisDocument";

/** The geometry of a step chart of a reading's rank, in a box `width` by `height`. */
export interface RankChart {
  /** The corners of the step line, left to right. */
  points: { x: number; y: number; rank: number }[];
  /** Where the line ends: at the right edge while the reading is held, earlier when it was dropped. */
  endX: number;
  worstRank: number;
  dropped?: LeftBeam;
  /** The stretch the chart's width stands for: times in quarter notes, or slice numbers without times. */
  domain: { from: number; to: number };
}

export interface ChartSize {
  width: number;
  height: number;
}

/** The fewest ranks the chart's height stands for, so that a move from 1 to 2 does not fill it. */
const MIN_RANKS = 8;

/** How far past its last change, in quarter notes, the chart follows a reading that is still held. */
const HELD_TAIL = 4;

/**
 * Lays out a rank history: time runs right, rank 1 is at the top, and lower ranks are compressed.
 * `timeOf` gives the time at which a slice begins; without it the steps are evenly spaced.
 * `heardUntil` is the time up to which the listener has heard: a reading still held is followed up to it,
 * and without it a little past the reading's last change.
 */
export function rankChart(
  history: RankStep[],
  size: ChartSize,
  timeOf?: (slice: number) => number,
  heardUntil?: number,
): RankChart {
  const held = history.filter((step): step is RankStep & { rank: number } => step.rank !== null);
  const dropped = history.find((step) => step.left_beam);
  const at = timeOf ?? ((slice: number) => slice);
  const from = at(history[0]?.slice ?? 0);
  const last = at(history.at(-1)?.slice ?? 0);
  const heldTo = heardUntil ?? last + (timeOf ? HELD_TAIL : 1);
  const to = Math.max(from + 1e-6, dropped ? last : heldTo);
  const worstRank = Math.max(MIN_RANKS, ...held.map((step) => step.rank));
  const x = (slice: number) => ((at(slice) - from) / (to - from)) * size.width;
  const y = (rank: number) => (Math.log(rank) / Math.log(worstRank)) * size.height;
  const points = held.map((step) => ({ x: x(step.slice), y: y(step.rank), rank: step.rank }));
  return { points, endX: size.width, worstRank, dropped: dropped?.left_beam, domain: { from, to } };
}

/** Writes the chart's step line as an SVG path. */
export function stepPath(chart: RankChart): string {
  const [first, ...rest] = chart.points;
  if (!first) return "";
  const steps = rest.map((point) => `H${round(point.x)} V${round(point.y)}`);
  return [`M${round(first.x)} ${round(first.y)}`, ...steps, `H${round(chart.endX)}`].join(" ");
}

/** Returns where a time lies across the chart, or undefined outside the stretch it shows. */
export function chartX(chart: RankChart, size: ChartSize, time: number): number | undefined {
  const { from, to } = chart.domain;
  return time < from || time > to ? undefined : ((time - from) / (to - from)) * size.width;
}

function round(value: number): number {
  return Math.round(value * 10) / 10;
}
