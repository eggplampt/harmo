import { expect, test } from "vitest";
import type {
  AnalysisDocument,
  HeldSegment,
  HeldTonicization,
  Moment,
  Tonicization,
} from "../analysisDocument";
import { listeningOf } from "../listening/listening";
import { analysis, keyChange, reading, segment, tonicization } from "../testing/documentBuilders";
import { keyLane } from "./keyLane";
import type { LaneBox } from "./lane";

/** The reading ranked first at the end: C, two chords in G, and C again. The chords in G are a tonicization of V within C. */
const spans = [
  segment(0, 2, "I", { reading: reading("C", "I") }),
  segment(2, 4, "V7", { reading: reading("G", "V7") }),
  segment(4, 6, "I", { reading: reading("G", "I") }),
  segment(6, 8, "I", { reading: reading("C", "I") }),
];
const into = keyChange(["C", "G"], 2, [0, "I", "IV"], { span: 1, pivot_span: 0 });
const outOf = keyChange(["G", "C"], 6, [4, "I", "V"], { span: 3, pivot_span: 2 });
const turn = tonicization(["C", "G", "V"], [2, 6], {
  last: 4,
  notation: "brief_key_area",
  spans: [1, 2],
});

const held = (start: number, end: number, key: string, figure: string): HeldSegment => ({
  start,
  end,
  reading: reading(key, figure),
});

/** One slice per chord. Until C comes back the listener hears a change of key to G. */
const slices = [0, 2, 4, 6].map((start) => ({ start, end: start + 2, measure: "1" }));
const moments: Moment[] = [
  { segments: [held(0, 2, "C", "I")] },
  { segments: [held(2, 4, "G", "V7")] },
  { segments: [held(4, 6, "G", "I")] },
  { segments: [held(6, 8, "C", "I")] },
];
const heldChanges = [
  { ...into, moments: [[1, 3]] as [number, number][] },
  { ...outOf, moments: [[3, 3]] as [number, number][] },
];

/** The listener stays committed to C; while the chords in G sound, G leads. Each stretch is known once it has sounded. */
const committed = [
  { slice: 0, time: 0, measure: "1", key: "C", leading_key: "C", beam_slice: 0 },
  { slice: 1, time: 2, measure: "1", key: "C", leading_key: "G", beam_slice: 1 },
  { slice: 3, time: 6, measure: "1", key: "C", leading_key: "C", beam_slice: 3 },
];

function documentWith(top: Tonicization[], heldTurns: HeldTonicization[]): AnalysisDocument {
  return analysis(spans, {
    slices,
    moments,
    committed_keys: committed,
    key_changes: { top: [into, outOf], held: heldChanges },
    tonicizations: { top, held: heldTurns },
  });
}

const heardAtReturn: HeldTonicization = { ...turn, moments: [[3, 3]] };
const nested = documentWith([turn], [heardAtReturn]);

function rowsAt(document: AnalysisDocument, slice?: number): LaneBox[][] {
  const listening = listeningOf(document)!;
  return keyLane(document, slice === undefined ? undefined : { listening, slice }).rows;
}

test("a tonicization is a box of its own under its music, labelled with the degree it turns toward", () => {
  expect(rowsAt(nested)[1]).toMatchObject([
    { start: 2, end: 6, label: "→ V", longLabel: "→ V (G major)", look: "nested" },
  ]);
});

test("the band of the key around a tonicization goes on across it", () => {
  expect(rowsAt(nested)[0]).toMatchObject([{ start: 0, end: 8, label: "C major" }]);
});

test("the way into and out of a tonicization has no pivot chord marked", () => {
  expect(rowsAt(nested)[3]).toEqual([]);
});

test("a reading without tonicizations keeps its key changes and their pivot chords", () => {
  expect(rowsAt(documentWith([], []))[3]).toHaveLength(2);
});

test("selecting a tonicization selects it by its index in the reading ranked first at the end", () => {
  expect(rowsAt(nested)[1]![0]!.selection).toEqual({ kind: "tonicization", tonicization: 0 });
});

test("until the old key comes back, the listener keeps the committed key and hears no tonicization", () => {
  expect(rowsAt(nested, 2).slice(0, 2)).toMatchObject([
    [{ start: 0, end: 6, label: "C major" }],
    [],
  ]);
});

test("until the old key comes back, the key of the chords is shown as the rival of the committed key", () => {
  expect(rowsAt(nested, 2)[2]).toMatchObject([{ start: 2, end: 6, label: "or G major" }]);
});

test("once the old key comes back, the listener hears the turn inside it", () => {
  expect(rowsAt(nested, 3).slice(0, 2)).toMatchObject([
    [{ start: 0, end: 8, label: "C major" }],
    [{ start: 2, end: 6, label: "→ V" }],
  ]);
});

test("a tonicization that later music gives up looks like any other while the listener hears it", () => {
  const givenUp: HeldTonicization = {
    ...tonicization(["C", "F", "IV"], [0, 2]),
    moments: [[0, 0]],
  };
  expect(rowsAt(documentWith([turn], [givenUp, heardAtReturn]), 0)[1]).toMatchObject([
    { label: "→ IV", selection: { kind: "heldTonicization", tonicization: 0 } },
  ]);
});

test("a tonicization still sounding ends where the listener's last chord of it ends", () => {
  const growing: HeldTonicization = {
    ...tonicization(["C", "G", "V"], [2, 2]),
    moments: [[1, 1]],
  };
  expect(rowsAt(documentWith([turn], [growing]), 1)[1]).toMatchObject([{ start: 2, end: 4 }]);
});

test("a chord applied to a key keeps the pivot chord of a real change to that key after it", () => {
  const applied = tonicization(["C", "G", "V"], [0, 2]);
  expect(rowsAt(documentWith([applied], []))[3]).toHaveLength(2);
});

test("a lane with tonicizations says which row is drawn inside the key bands", () => {
  expect(keyLane(nested, undefined).nestedRow).toBe(1);
});

test("a lane without tonicizations has no row drawn inside the key bands", () => {
  expect(keyLane(documentWith([], []), undefined).nestedRow).toBeUndefined();
});
