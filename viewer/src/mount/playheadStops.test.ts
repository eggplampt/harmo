import { expect, test } from "vitest";
import type { Moment } from "../analysisDocument";
import { analysis, keyChange, reading, segment, tonicization } from "../testing/documentBuilders";
import { pieceOf } from "./piece";
import { stopAfterStep } from "./playheadStops";

/** C, a turn toward G that C follows at once, and then a change of key to A minor. */
const keys = ["C", "G", "C", "a"];
const spans = keys.map((key, index) =>
  segment(index * 2, index * 2 + 2, "I", { reading: reading(key, "I") }),
);
const slices = spans.map(({ start, end }) => ({ start, end, measure: "1" }));
const moments: Moment[] = spans.map(({ start, end, reading: held }) => ({
  segments: [{ start, end, reading: held }],
}));
const place = (slice: number) => ({ slice, time: slice * 2, measure: "1" });
const changes = [
  keyChange(["C", "G"], 2, undefined, { span: 1, heard: place(1) }),
  keyChange(["G", "C"], 4, undefined, { span: 2, heard: place(2) }),
  keyChange(["C", "a"], 6, undefined, { span: 3, heard: place(3) }),
];
const turn = tonicization(["C", "G", "V"], [2, 4], {
  notation: "brief_key_area",
  spans: [1, 1],
  heard: place(2),
});

const piece = pieceOf({
  analysis: analysis(spans, {
    slices,
    moments,
    key_changes: { top: changes, held: [] },
    tonicizations: { top: [turn], held: [] },
  }),
});

test("a step to the next key change passes over the way into and out of a tonicization", () => {
  expect(stopAfterStep(piece, 0, "keyChange", 1)).toEqual({
    position: 3,
    selection: { kind: "reading", span: 3, offer: null },
  });
});

test("a step to the next tonicization stops where the listener first heard it", () => {
  expect(stopAfterStep(piece, 0, "tonicization", 1)).toEqual({
    position: 2,
    selection: { kind: "tonicization", tonicization: 0 },
  });
});

test("a step back from the end reaches the last tonicization", () => {
  expect(stopAfterStep(piece, 4, "tonicization", -1).position).toBe(2);
});

test("the playhead stays where it is when no tonicization lies ahead", () => {
  expect(stopAfterStep(piece, 2, "tonicization", 1)).toEqual({ position: 2 });
});
