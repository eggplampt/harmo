import { expect, test } from "vitest";
import type { AnalysisDocument, HeldKeyChange, HeldSegment, Moment } from "../analysisDocument";
import { listeningOf } from "../listening/listening";
import { analysis, keyChange, reading, segment } from "../testing/documentBuilders";
import { keyLane } from "./keyLane";
import type { LaneBox } from "./lane";

/** The reading ranked first at the end: IV in C, then G from the dominant seventh on. The C chord is the pivot. */
const spans = [
  segment(0, 2, "I", { reading: reading("C", "I") }),
  segment(2, 4, "IV", { reading: reading("C", "IV") }),
  segment(4, 6, "V7", { reading: reading("G", "V7") }),
];
const top = keyChange(["C", "G"], 4, [2, "IV", "I"], { span: 2, pivot_span: 1 });

const held = (start: number, end: number, key: string, figure: string): HeldSegment => ({
  start,
  end,
  reading: reading(key, figure),
});

/** One slice per chord. After the third, the listener first hears G; before it, all three chords in C. */
const slices = [0, 2, 4, 6].map((start) => ({ start, end: start + 2, measure: "1" }));
const moments: Moment[] = [
  { segments: [held(0, 2, "C", "I")] },
  { segments: [held(2, 4, "C", "IV")] },
  { segments: [held(4, 6, "C", "V7/V")] },
  { segments: [held(4, 8, "G", "V7")] },
];

function documentWith(heldChanges: HeldKeyChange[]): AnalysisDocument {
  return analysis(spans, { slices, moments, key_changes: { top: [top], held: heldChanges } });
}

const heardLater: HeldKeyChange = { ...top, moments: [[3, 3]] };
const givenUp: HeldKeyChange = {
  ...keyChange(["C", "F"], 2, [0, "I", "V"]),
  moments: [[1, 2]],
};

function pivotsAt(document: AnalysisDocument, slice?: number): LaneBox[] {
  const listening = listeningOf(document)!;
  const heard = slice === undefined ? undefined : { listening, slice };
  return keyLane(document, heard).rows[3]!;
}

test("the reading ranked first at the end marks the pivot chord under its music with a double label", () => {
  expect(pivotsAt(documentWith([heardLater]))).toMatchObject([
    { start: 2, end: 4, label: "IV = I", longLabel: "pivot C: IV = G: I", look: "pivot" },
  ]);
});

test("selecting the mark of a pivot chord selects its key change", () => {
  expect(pivotsAt(documentWith([heardLater]))[0]?.selection).toEqual({ kind: "pivot", change: 0 });
});

test("before the listener hears the new key the chord has no double label", () => {
  expect(pivotsAt(documentWith([heardLater]), 2)).toEqual([]);
});

test("the double label appears at the moment the listener hears the chord as the pivot", () => {
  expect(pivotsAt(documentWith([heardLater]), 3)).toMatchObject([
    { start: 2, label: "IV = I", selection: { kind: "heldPivot", change: 0 } },
  ]);
});

test("a pivot chord that later music gives up looks like any other while the listener hears it", () => {
  expect(pivotsAt(documentWith([givenUp, heardLater]), 1)).toMatchObject([
    { start: 0, label: "I = V", selection: { kind: "heldPivot", change: 0 } },
  ]);
});

test("a key change without a pivot chord gets no mark", () => {
  const document = analysis(spans, { key_changes: { top: [keyChange(["C", "G"], 4)], held: [] } });
  expect(keyLane(document, undefined).rows[3]).toEqual([]);
});

test("a document that lists no key changes gets no marks", () => {
  expect(keyLane(analysis(spans), undefined).rows[3]).toEqual([]);
});
