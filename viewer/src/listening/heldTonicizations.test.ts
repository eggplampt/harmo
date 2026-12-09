import { expect, test } from "vitest";
import type { HeldTonicization } from "../analysisDocument";
import { analysis, tonicization } from "../testing/documentBuilders";
import { finalTonicizationOf, isSameTurn, tonicizationsHeldAt } from "./heldTonicizations";

const top = tonicization(["C", "G", "V"], [2, 6]);
const heldEarly: HeldTonicization = {
  ...tonicization(["C", "F", "IV"], [0, 2]),
  moments: [[0, 1]],
};
const heldLater: HeldTonicization = { ...tonicization(["C", "G", "V"], [2, 4]), moments: [[2, 3]] };
const document = analysis([], { tonicizations: { top: [top], held: [heldEarly, heldLater] } });

test("the tonicizations held after a slice are those whose moments take it in", () => {
  expect(tonicizationsHeldAt(document, 1).map(({ index }) => index)).toEqual([0]);
});

test("a document that lists no tonicizations has none held", () => {
  expect(tonicizationsHeldAt(analysis([]), 0)).toEqual([]);
});

test("a held tonicization is that of the reading ranked first at the end when it turns toward the same key from the same place", () => {
  expect(finalTonicizationOf(document, heldLater)?.index).toBe(0);
});

test("a held tonicization that the reading ranked first at the end lacks has none there", () => {
  expect(finalTonicizationOf(document, heldEarly)).toBeUndefined();
});

test("turns toward the same key from different places are different turns", () => {
  expect(isSameTurn(top, { ...top, start: 4 })).toBe(false);
});
