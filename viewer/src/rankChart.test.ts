import { expect, test } from "vitest";
import { rankChart, stepPath } from "./rankChart";

const size = { width: 100, height: 30 };
const left_beam = { time: 43, measure: "16", last_rank: 8, cause: "beam_width" as const };

test("rank 1 is at the top of the chart", () => {
  expect(rankChart([{ slice: 5, rank: 1 }], size).points[0]?.y).toBe(0);
});

test("the worst rank reached is at the bottom of the chart", () => {
  const chart = rankChart(
    [
      { slice: 5, rank: 1 },
      { slice: 6, rank: 20 },
    ],
    size,
  );
  expect(chart.points[1]?.y).toBeCloseTo(30);
});

test("a reading still held runs to the right edge", () => {
  expect(
    rankChart(
      [
        { slice: 5, rank: 2 },
        { slice: 7, rank: 1 },
      ],
      size,
    ).endX,
  ).toBe(100);
});

test("a dropped reading ends where it was dropped", () => {
  const history = [
    { slice: 0, rank: 1 },
    { slice: 2, rank: 8 },
    { slice: 4, rank: null, left_beam },
  ];
  expect(rankChart(history, size)).toMatchObject({ endX: 100, dropped: left_beam });
});

test("the step line moves across before it moves up or down", () => {
  const chart = rankChart(
    [
      { slice: 0, rank: 8 },
      { slice: 1, rank: 1 },
    ],
    size,
  );
  expect(stepPath(chart)).toBe("M0 30 H50 V0 H100");
});
