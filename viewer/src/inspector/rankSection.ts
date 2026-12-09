import type { RankStep, Slice } from "../analysisDocument";
import { el, svgEl } from "../dom/element";
import { type RankChart, chartX, rankChart, stepPath } from "../rankChart";
import { droppedWords } from "../wording/droppedWords";
import { section } from "./parts";

const PLOT = { width: 250, height: 44 };
const MARGIN = { left: 22, top: 12, bottom: 16 };

const charts = new WeakMap<Element, RankChart>();

/** The times of the slices, and for the listener at a moment the last slice heard. */
export interface RankTimes {
  slices?: Slice[];
  /** The slice up to which the listener has heard. The history is shown up to it and no further. */
  until?: number;
}

/** Builds the step chart of how a reading's rank moved, with what became of it in words. */
export function rankSection(
  whole: RankStep[],
  startMeasure: string,
  { slices, until }: RankTimes = {},
): HTMLElement | null {
  const history = until === undefined ? whole : whole.filter((step) => step.slice <= until);
  if (history.length === 0) return null;
  const timeOf = slices && ((slice: number) => slices[slice]?.start ?? slices.at(-1)!.end);
  const heardUntil = until === undefined ? undefined : slices?.[until]?.end;
  const chart = rankChart(history, PLOT, timeOf, heardUntil);
  const kept =
    until === undefined
      ? "Still kept in mind when the piece ends."
      : "Still kept in mind at the playhead.";
  const outcome = chart.dropped ? droppedWords(chart.dropped) : kept;
  const note = `Its place among the readings the listener kept in mind, from m. ${startMeasure} on; 1 is the reading ranked first.${slices ? " The line marks the playhead." : ""}`;
  return section(
    "How its rank moved",
    [drawChart(chart, slices), el("p", "outcome", outcome)],
    note,
  );
}

/** Moves the playhead marker of every rank chart in a panel to a time. */
export function placeRankMarkers(panel: HTMLElement, time: number): void {
  for (const marker of panel.querySelectorAll<SVGElement>(".rank-playhead")) {
    const chart = charts.get(marker);
    const x = chart && chartX(chart, PLOT, time);
    marker.style.display = x === undefined ? "none" : "";
    if (x !== undefined) marker.setAttribute("transform", `translate(${x.toFixed(1)} 0)`);
  }
}

function drawChart(chart: RankChart, slices?: Slice[]): SVGElement {
  const height = PLOT.height + MARGIN.top + MARGIN.bottom;
  const svg = svgEl("svg", {
    viewBox: `0 0 ${PLOT.width + MARGIN.left + 8} ${height}`,
    class: "rank-chart",
    role: "img",
  });
  svg.setAttribute(
    "aria-label",
    `Rank over time: ${chart.points.map((point) => point.rank).join(", ")}`,
  );
  const plot = svgEl("g", { transform: `translate(${MARGIN.left} ${MARGIN.top})` });
  const marker = svgEl("line", {
    x1: 0,
    x2: 0,
    y1: -6,
    y2: PLOT.height + 4,
    class: "rank-playhead",
  });
  charts.set(marker, chart);
  plot.append(
    svgEl("line", { x1: 0, x2: PLOT.width, y1: 0, y2: 0, class: "rank-grid" }),
    svgEl("text", { x: -6, y: 3, class: "rank-tick" }, "1"),
    svgEl("text", { x: -6, y: PLOT.height + 3, class: "rank-tick" }, String(chart.worstRank)),
    ...(slices ? timeLabels(chart, slices) : []),
    svgEl("path", { d: stepPath(chart), class: "rank-line" }),
    ...rankLabels(chart),
    ...(chart.dropped
      ? [
          svgEl("circle", {
            cx: chart.endX,
            cy: chart.points.at(-1)?.y ?? 0,
            r: 3,
            class: "rank-end",
          }),
        ]
      : []),
    ...(slices ? [marker] : []),
  );
  svg.append(plot);
  return svg;
}

/** Labels the two ends of the time axis with their measures. */
function timeLabels(chart: RankChart, slices: Slice[]): SVGElement[] {
  const measureAt = (time: number) =>
    slices.findLast((slice) => slice.start <= time + 1e-6)?.measure ?? "";
  // The axis ends where the last slice of the history ends, so its last measure is the one that slice lies in.
  const measureBefore = (time: number) =>
    slices.findLast((slice) => slice.start < time - 1e-6)?.measure ?? "";
  const y = PLOT.height + 14;
  return [
    svgEl("text", { x: 0, y, class: "rank-time" }, `m. ${measureAt(chart.domain.from)}`),
    svgEl(
      "text",
      { x: PLOT.width, y, class: "rank-time rank-time-end" },
      `m. ${measureBefore(chart.domain.to)}`,
    ),
  ];
}

/** Labels each corner with its rank where the corners are far enough apart to read. */
function rankLabels(chart: RankChart): SVGElement[] {
  const LABEL_GAP = 14;
  let lastX = -Infinity;
  return chart.points.flatMap((point) => {
    if (point.x - lastX < LABEL_GAP) return [];
    lastX = point.x;
    return [
      svgEl("text", { x: point.x + 2, y: point.y - 3, class: "rank-label" }, String(point.rank)),
    ];
  });
}
