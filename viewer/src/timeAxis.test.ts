import { expect, test } from "vitest";
import { monotonicAnchors, proportionalAxis, timeAtX, xAtTime } from "./timeAxis";

const axis = {
  anchors: [
    { time: 0, x: 10 },
    { time: 1, x: 50 },
    { time: 3, x: 90 },
  ],
  width: 100,
};

test("a time at an anchor lies at the anchor's position", () => {
  expect(xAtTime(axis, 1)).toBe(50);
});

test("a time between two anchors is interpolated between their positions", () => {
  expect(xAtTime(axis, 2)).toBe(70);
});

test("a time before the first anchor lies at the first anchor", () => {
  expect(xAtTime(axis, -1)).toBe(10);
});

test("a time after the last anchor lies at the last anchor", () => {
  expect(xAtTime(axis, 9)).toBe(90);
});

test("a position maps back to the time it was computed from", () => {
  expect(timeAtX(axis, xAtTime(axis, 2.5))).toBeCloseTo(2.5);
});

test("a proportional axis gives every quarter note the same width", () => {
  expect(xAtTime(proportionalAxis(8, 50), 3)).toBe(150);
});

test("an anchor drawn to the left of an earlier one is dropped", () => {
  const anchors = [
    { time: 0, x: 20 },
    { time: 0.1, x: 12 },
    { time: 1, x: 40 },
  ];
  expect(monotonicAnchors(anchors).map((anchor) => anchor.time)).toEqual([0, 1]);
});

test("anchors are put in time order", () => {
  const anchors = [
    { time: 2, x: 40 },
    { time: 1, x: 20 },
  ];
  expect(monotonicAnchors(anchors).map((anchor) => anchor.x)).toEqual([20, 40]);
});
