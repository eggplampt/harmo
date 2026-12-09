import { expect, test } from "vitest";
import type { ExpertCadence } from "../expertDocument";
import { sentenceFaults } from "../testing/sentenceFaults";
import { expertCadenceBoxes } from "./expertCadenceBoxes";

function hintOf(extra: Partial<ExpertCadence>): string {
  const cadence = { time: 4, kind: "PAC", key: "G", is_found: true, engine_kind: "PAC", ...extra };
  const cadences = { are_phrase_endings: cadence.kind === null, labels: [cadence] };
  return expertCadenceBoxes({ piece: "piece", analysts: [], cadences })[0]!.hint;
}

const CASES: [string, Partial<ExpertCadence>, string][] = [
  [
    "a cadence harmo has",
    {},
    "The expert marks a perfect authentic cadence in G here; harmo's reading ranked first has the same.",
  ],
  [
    "a cadence harmo hears as another kind",
    { engine_kind: "IAC" },
    "The expert marks a perfect authentic cadence in G here; harmo's reading ranked first has an imperfect authentic cadence.",
  ],
  [
    "a cadence harmo lacks",
    { is_found: false, engine_kind: null },
    "The expert marks a perfect authentic cadence in G here; harmo's reading ranked first has no cadence within a quarter note of it.",
  ],
  [
    "a cadence without a key",
    { kind: "HC", key: null, engine_kind: "HC" },
    "The expert marks a half cadence here; harmo's reading ranked first has the same.",
  ],
  [
    "a phrase ending harmo has",
    { kind: null, engine_kind: null },
    "The expert marks a phrase ending here; harmo's reading ranked first has the same.",
  ],
  [
    "a phrase ending harmo lacks",
    { kind: null, is_found: false, engine_kind: null },
    "The expert marks a phrase ending here; harmo's reading ranked first has no phrase ending within a quarter note of it.",
  ],
];

test.each(CASES)("the hover text of %s says what each reading has", (_, extra, hint) => {
  expect(hintOf(extra)).toBe(hint);
});

test.each(CASES)("the hover text of %s is well formed", (_, extra) => {
  expect(sentenceFaults(hintOf(extra))).toEqual([]);
});
