import { expect, test } from "vitest";
import type {
  CadencePlace,
  HeldCadence,
  KeyChangeReading,
  OfferedMark,
  TonicizationReading,
} from "../analysisDocument";
import type { Heard } from "../lanes/heard";
import { analysis, keyChange, tonicization } from "../testing/documentBuilders";
import type { Listening } from "./listening";
import { isOfferedShown, offeredNearKeyChange, offeredShownAt } from "./offeredMarks";

const heardBy = { heard_by: [{ rank: 2, key: "G", figure: "V", score_gap: 0.4 }] };

/** An offered mark at slice 3, which the listener knows of after slice 6. */
function offered<Mark>(mark: Mark, inTop = false): OfferedMark<Mark> {
  return { ...mark, ...heardBy, heard: { slice: 6, time: 6, measure: "2" }, in_top: inTop };
}

const halfCadence: CadencePlace = { kind: "HC", key: "G", slice: 3, time: 3, measure: "1" };

/** The listener after a slice of a piece of ten one-beat slices, with no reading held. */
function heardAfter(slice: number): Heard {
  const slices = Array.from({ length: 10 }, (_, at) => ({ start: at, end: at + 1, measure: "1" }));
  const listening: Listening = { slices, held: slices.map(() => []), places: new Map() };
  return { listening, slice };
}

const document = analysis([], {
  cadences: {
    top: [],
    only_held_at_moment: [],
    only_in_top: [],
    offered: [offered(halfCadence), offered({ ...halfCadence, kind: "PAC" }, true)],
  },
});

test("the whole-piece view shows what the reading ranked first at the end does not hear", () => {
  expect(offeredShownAt(document, undefined).cadences.map(({ index }) => index)).toEqual([0]);
});

test("the listener does not know of an offered hearing before its readings are judged", () => {
  expect(offeredShownAt(document, heardAfter(5)).cadences).toEqual([]);
});

test("the listener knows of every offered hearing once its readings are judged", () => {
  expect(offeredShownAt(document, heardAfter(6)).cadences).toHaveLength(2);
});

test("the listener is not shown an offered cadence that the reading held then has", () => {
  const held: HeldCadence = { ...halfCadence, moments: [[6, 9]] };
  const withHeld = { ...document, cadences: { ...document.cadences, held: [held] } };
  expect(offeredShownAt(withHeld, heardAfter(7)).cadences.map(({ index }) => index)).toEqual([1]);
});

test("a selection of an offered mark that a point of view does not show is not shown", () => {
  expect(isOfferedShown(document, undefined, { kind: "offeredCadence", mark: 1 })).toBe(false);
});

test("a tonicization toward the new key is another hearing of a key change near it", () => {
  const turn: TonicizationReading = tonicization(["C", "G", "V"], [10, 14]);
  const withTurn = analysis([], {
    tonicizations: { top: [], held: [], offered: [offered(turn)] },
  });
  const change: KeyChangeReading = keyChange(["C", "G"], 12);
  const near = offeredNearKeyChange(offeredShownAt(withTurn, undefined), change);
  expect(near.tonicizations).toHaveLength(1);
});
