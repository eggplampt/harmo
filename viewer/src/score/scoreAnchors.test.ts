import { expect, test } from "vitest";
import {
  entryTimes,
  limitedSpacing,
  plainPixelsPerQuarter,
  scoreAnchors,
  spacingForLabels,
  wideningForLabels,
} from "./scoreAnchors";

const positions: Record<string, number> = { a: 10, b: 14, c: 10, d: 60, rest: 90 };
const positionOf = (id: string) => positions[id];

test("an onset is anchored at the middle position of its notes", () => {
  const timemap = [{ qstamp: 0, on: ["a", "b", "c"] }];
  expect(scoreAnchors(timemap, positionOf)).toEqual([{ time: 0, x: 10 }]);
});

test("an onset with only a rest is anchored at the rest", () => {
  const timemap = [
    { qstamp: 0, on: ["a"] },
    { qstamp: 2, restsOn: ["rest"] },
  ];
  expect(scoreAnchors(timemap, positionOf).at(-1)).toEqual({ time: 2, x: 90 });
});

test("an entry whose notes are not drawn gives no anchor", () => {
  expect(scoreAnchors([{ qstamp: 0, on: ["missing"] }], positionOf)).toEqual([]);
});

test("times count from the measure starts given when the measures match", () => {
  const timemap = [{ qstamp: 0, measureOn: "m1" }, { qstamp: 4, measureOn: "m2" }, { qstamp: 5 }];
  expect(entryTimes(timemap, [0, 3])).toEqual([0, 3, 4]);
});

test("times are the engraver's own when the measures do not match", () => {
  const timemap = [
    { qstamp: 0, measureOn: "m1" },
    { qstamp: 4, measureOn: "m2" },
  ];
  expect(entryTimes(timemap, [0])).toEqual([0, 4]);
});

test("the spacing grows until a typical span has room for its label", () => {
  expect(spacingForLabels([1, 1, 2], 38, 0.25)).toBeCloseTo(0.5);
});

test("the spacing stays when typical spans already have room", () => {
  expect(spacingForLabels([2, 2, 4], 60, 0.25)).toBe(0.25);
});

test("the spacing grows at most threefold", () => {
  expect(limitedSpacing(2, 0.25)).toBe(0.75);
});

test("the music widens until the label with the least room fits", () => {
  const needs = [
    { start: 0, end: 1, width: 60 },
    { start: 1, end: 3, width: 60 },
  ];
  expect(wideningForLabels(needs, (start, end) => (end - start) * 40)).toBe(1.5);
});

test("single labels widen the music by half at most", () => {
  const needs = [{ start: 0, end: 0.25, width: 60 }];
  expect(wideningForLabels(needs, (start, end) => (end - start) * 40)).toBe(1.5);
});

test("the music keeps its width when every label fits", () => {
  const needs = [{ start: 0, end: 2, width: 60 }];
  expect(wideningForLabels(needs, (start, end) => (end - start) * 40)).toBe(1);
});

test("the plain axis gives a typical span room for its label", () => {
  expect(plainPixelsPerQuarter([1, 1, 1])).toBe(76);
});
