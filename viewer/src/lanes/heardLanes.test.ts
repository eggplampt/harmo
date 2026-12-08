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

test("the first row shows the reading as heard up to the playhead", () => {
  expect(at(rowsOf(51, "numerals")[0]!, 39)).toMatchObject({ label: "V7", revised: true });
});

test("a segment heard at the time that the final reading revises says what replaced it and when", () => {
  expect(at(rowsOf(51, "numerals")[0]!, 39)?.hint).toBe(
    "V7 in C, m. 14. Revised at m. 16: the final reading here is V7/IV in G. Open to interpretation: these readings are close.",
  );
});

test("a segment heard at the time that the final reading keeps selects the final reading's span", () => {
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

test("the key lane follows the reading as heard up to the playhead", () => {
  expect(rowsOf(51, "key")[0]?.map((box) => box.label)).toEqual(["G major", "C major"]);
});

test("a cadence is shown once the listener has heard it", () => {
  expect([49, 50].map((slice) => rowsOf(slice, "cadences").flat().length)).toEqual([1, 2]);
});

const endingMarks = (slice: number) =>
  rowsOf(slice, "phrases")[0]!.flatMap((box) => box.mark ?? []);

test("the phrase endings shown are those of the reading as heard up to the playhead", () => {
  expect(endingMarks(51)).toEqual([10, 19, 28, 40]);
});

test("an ending heard for a while and given up is marked as revised while it is heard", () => {
  expect(rowsOf(50, "phrases")[0]?.find((box) => box.mark === 37)).toMatchObject({
    label: "ends here",
    revised: true,
    selection: { kind: "heldPhrase" },
  });
});

test("an ending is not shown before the listener hears it", () => {
  expect(endingMarks(49)).toEqual([10, 19, 28]);
});

test("the phrase that has not ended yet stays open", () => {
  expect(rowsOf(30, "phrases")[0]?.at(-1)).toMatchObject({ start: 20, open: true });
});

test("the final view keeps a trace of an ending that was heard at the time and given up", () => {
  const final = laneContentsAt(chorale001, undefined).find((lane) => lane.id === "phrases")!;
  expect(final.rows[1]).toMatchObject([{ mark: 37, ghost: true }]);
});

test("after the last slice the first row is the final reading", () => {
  const final = laneContentsAt(chorale001, undefined).find((lane) => lane.id === "numerals")!
    .rows[0]!;
  expect(rowsOf(79, "numerals")[0]?.map((box) => [box.start, box.label])).toEqual(
    final.map((box) => [box.start, box.label]),
  );
});
