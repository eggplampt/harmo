import { expect, test } from "vitest";
import { listeningOf } from "../listening/listening";
import { chorale001 } from "../testing/chorale001";
import { selectionFor } from "./selectionAcrossViews";

const listening = listeningOf(chorale001)!;
const heard = { listening, slice: 50 };

test("a span of the reading ranked first at the end is taken as the chord the listener holds over its start", () => {
  expect(selectionFor(chorale001, heard, { kind: "reading", span: 34, offer: null })).toEqual({
    kind: "held",
    start: 37,
    offer: null,
  });
});

test("a span of the reading ranked first at the end that the listener has not heard yet has nothing to show", () => {
  expect(
    selectionFor(chorale001, heard, { kind: "reading", span: 40, offer: null }),
  ).toBeUndefined();
});

test("a chord the listener holds is taken as the span of the reading ranked first at the end over its start", () => {
  expect(selectionFor(chorale001, undefined, { kind: "held", start: 38, offer: 1 })).toEqual({
    kind: "reading",
    span: 34,
    offer: null,
  });
});

test("a label of the listener's view stays as it is for the listener", () => {
  const selection = { kind: "heldKey", slice: 0 } as const;
  expect(selectionFor(chorale001, heard, selection)).toBe(selection);
});

test("the committed key has no label in the final view", () => {
  expect(selectionFor(chorale001, undefined, { kind: "heldKey", slice: 0 })).toBeUndefined();
});

test("an ending the listener gave up has no label in the final view", () => {
  expect(selectionFor(chorale001, undefined, { kind: "heldPhrase", phrase: 3 })).toBeUndefined();
});
