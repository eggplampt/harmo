import { expect, test } from "vitest";
import { listeningOf } from "../listening/listening";
import { chorale001 } from "../testing/chorale001";
import type { LaneBox } from "./lane";
import { laneContentsAt } from "./laneContentsAt";

const listening = listeningOf(chorale001)!;
const lanesAt = (slice: number) => laneContentsAt(chorale001, { listening, slice });
const rowsOf = (slice: number, id: string) => lanesAt(slice).find((lane) => lane.id === id)!.rows;
const at = (boxes: LaneBox[], time: number) =>
  boxes.find((box) => box.start <= time && time < box.end);

test("the first row shows the segments held at the moment", () => {
  expect(at(rowsOf(51, "numerals")[0]!, 39)).toMatchObject({ label: "V7", revised: true });
});

test("a held segment that the final reading revises says what replaced it and when", () => {
  expect(at(rowsOf(51, "numerals")[0]!, 39)?.hint).toBe(
    "V7 in C, m. 14. Revised at m. 16: the final reading here is V7/IV in G. (open to interpretation: these readings are close)",
  );
});

test("a held segment that the final reading keeps selects the final reading's span", () => {
  expect(at(rowsOf(51, "numerals")[0]!, 36)).toMatchObject({
    label: "V7",
    revised: undefined,
    selection: { kind: "reading" },
  });
});

test("nothing is shown of the music after the slice sounding", () => {
  expect(
    Math.max(...lanesAt(51).flatMap((lane) => lane.rows.flat().map((box) => box.start))),
  ).toBeLessThan(42);
});

test("the readings offered so far are stacked under the music they were offered for", () => {
  expect(at(rowsOf(51, "numerals")[1]!, 39)?.label).toBe("G: V7/IV");
});

test("the readings of a span not yet offered are not shown", () => {
  expect(at(rowsOf(50, "numerals")[1]!, 39)).toBeUndefined();
});

test("the key lane follows the segments held at the moment", () => {
  expect(rowsOf(51, "key")[0]?.map((box) => box.label)).toEqual(["G major", "C major"]);
});

test("a cadence is shown from the moment the listener holds it", () => {
  expect([49, 50].map((slice) => rowsOf(slice, "cadences").flat().length)).toEqual([1, 2]);
});

test("the phrase endings shown are those heard so far", () => {
  expect(rowsOf(51, "phrases")[0]?.length).toBe(4);
});

test("an ending heard at the time and given up is shown as a trace", () => {
  expect(rowsOf(51, "phrases")[1]).toMatchObject([{ mark: 37, ghost: true }]);
});

test("after the last slice the first row is the final reading", () => {
  const final = laneContentsAt(chorale001, undefined).find((lane) => lane.id === "numerals")!
    .rows[0]!;
  expect(rowsOf(79, "numerals")[0]?.map((box) => [box.start, box.label])).toEqual(
    final.map((box) => [box.start, box.label]),
  );
});
