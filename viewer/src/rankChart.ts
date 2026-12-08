import type { LeftBeam, RankStep } from "./analysisDocument";

/** The geometry of a step chart of a reading's rank, in a box `width` by `height`. */
export interface RankChart {
  /** The corners of the step line, left to right. */
  points: { x: number; y: number; rank: number }[];
  /** Where the line ends: at the right edge while the reading is held, earlier when it was dropped. */
  endX: number;
  worstRank: number;
  dropped?: LeftBeam;
}

export interface ChartSize {
  width: number;
  height: number;
}

/** Lays out a rank history: time runs right, rank 1 is at the top, and lower ranks are compressed. */
export function rankChart(history: RankStep[], size: ChartSize): RankChart {
  const held = history.filter((step): step is RankStep & { rank: number } => step.rank !== null);
  const dropped = history.find((step) => step.left_beam);
  const [first, last] = [history[0]?.slice ?? 0, history.at(-1)?.slice ?? 0];
  const steps = Math.max(1, last - first + (dropped ? 0 : 1));
  const worstRank = Math.max(MIN_RANKS, ...held.map((step) => step.rank));
  const x = (slice: number) => ((slice - first) / steps) * size.width;
  const y = (rank: number) => (Math.log(rank) / Math.log(worstRank)) * size.height;
  const points = held.map((step) => ({ x: x(step.slice), y: y(step.rank), rank: step.rank }));
  return {
    points,
    endX: dropped ? x(dropped.slice) : size.width,
    worstRank,
    dropped: dropped?.left_beam,
  };
}

/** The fewest ranks the chart's height stands for, so that a move from 1 to 2 does not fill it. */
const MIN_RANKS = 8;

/** Writes the chart's step line as an SVG path. */
export function stepPath(chart: RankChart): string {
  const [first, ...rest] = chart.points;
  if (!first) return "";
  const steps = rest.map((point) => `H${round(point.x)} V${round(point.y)}`);
  return [`M${round(first.x)} ${round(first.y)}`, ...steps, `H${round(chart.endX)}`].join(" ");
}

function round(value: number): number {
  return Math.round(value * 10) / 10;
}
