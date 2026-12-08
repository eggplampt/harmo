import { expect, test } from "vitest";
import { xAtTime } from "../timeAxis";
import { roomyAxis, widestRooms } from "./labelRoom";

test("the labels that begin together ask for the room of the widest", () => {
  const needs = [
    { start: 2, end: 3, width: 40 },
    { start: 2, end: 3, width: 70 },
    { start: 0, end: 2, width: 30 },
  ];
  expect(widestRooms(needs)).toEqual([
    { time: 0, width: 30 },
    { time: 2, width: 70 },
  ]);
});

test("a chord with room for its label keeps its width on the plain axis", () => {
  const axis = roomyAxis(4, 50, [{ time: 0, width: 60 }]);
  expect(axis.width).toBe(200);
});

test("a short chord is widened until its label fits", () => {
  const axis = roomyAxis(4, 50, [
    { time: 0, width: 30 },
    { time: 2, width: 70 },
    { time: 2.5, width: 30 },
  ]);
  expect(xAtTime(axis, 2.5) - xAtTime(axis, 2)).toBe(70);
});

test("the music after a widened chord is moved on, not squeezed", () => {
  const axis = roomyAxis(4, 50, [
    { time: 2, width: 70 },
    { time: 2.5, width: 30 },
  ]);
  expect(axis.width - xAtTime(axis, 2.5)).toBe(75);
});
