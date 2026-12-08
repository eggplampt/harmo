import type { RankStep } from "../analysisDocument";
import { el, svgEl } from "../dom/element";
import { type RankChart, rankChart, stepPath } from "../rankChart";
import { droppedWords } from "../wording/droppedWords";
import { section } from "./parts";

const PLOT = { width: 250, height: 44 };
const MARGIN = { left: 22, top: 12, bottom: 6 };

/** Builds the step chart of how a reading's rank moved, with what became of it in words. */
export function rankSection(history: RankStep[], startMeasure: string): HTMLElement | null {
  if (history.length === 0) return null;
  const chart = rankChart(history, PLOT);
  const outcome = chart.dropped ? droppedWords(chart.dropped) : "Still held when the piece ends.";
  const note = `Its place among the readings the listener kept in mind, from m. ${startMeasure} on. Each step to the right is a change in the notes sounding; 1 is the strongest reading.`;
  return section("How its rank moved", [drawChart(chart), el("p", "outcome", outcome)], note);
}

function drawChart(chart: RankChart): SVGElement {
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
  plot.append(
    svgEl("line", { x1: 0, x2: PLOT.width, y1: 0, y2: 0, class: "rank-grid" }),
    svgEl("text", { x: -6, y: 3, class: "rank-tick" }, "1"),
    svgEl("text", { x: -6, y: PLOT.height + 3, class: "rank-tick" }, String(chart.worstRank)),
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
  );
  svg.append(plot);
  return svg;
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
