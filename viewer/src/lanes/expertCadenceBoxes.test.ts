import { expect, test } from "vitest";
import type { ExpertCadence } from "../expertDocument";
import { sentenceFaults } from "../testing/sentenceFaults";
import { expertCadenceBoxes } from "./expertCadenceBoxes";

function hintOf(extra: Partial<ExpertCadence>): string {
  const cadence = {
    time: 4,
    kind: "PAC",
    key: "G",
    is_found: true,
    engine_kind: "PAC",
    is_ranked_first: true,
    ...extra,
  };
  const cadences = { are_phrase_endings: cadence.kind === null, labels: [cadence] };
  return expertCadenceBoxes({ piece: "piece", analysts: [], cadences })[0]!.hint;
}

const PAC = "The expert marks a perfect authentic cadence in G here";

const CASES: [string, Partial<ExpertCadence>, string][] = [
  [
    "a cadence the reading ranked first hears",
    {},
    `${PAC}; the reading harmo ranks first two bars on hears the same.`,
  ],
  [
    "a cadence only a later reading hears",
    { is_ranked_first: false },
    `${PAC}; a reading harmo offers two bars on, after the first, hears the same.`,
  ],
  [
    "a cadence harmo hears as another kind",
    { is_found: false, engine_kind: "IAC" },
    `${PAC}; the reading harmo ranks first two bars on hears an imperfect authentic cadence, and none hears the same.`,
  ],
  [
    "a cadence harmo lacks",
    { is_found: false, engine_kind: null, is_ranked_first: false },
    `${PAC}; no reading harmo offers two bars on hears a cadence within a quarter note of it.`,
  ],
  [
    "a cadence without a key",
    { kind: "HC", key: null, engine_kind: "HC" },
    "The expert marks a half cadence here; the reading harmo ranks first two bars on hears the same.",
  ],
  [
    "a phrase ending harmo has",
    { kind: null, engine_kind: null },
    "The expert marks a phrase ending here; the reading harmo ranks first two bars on ends a phrase there too.",
  ],
  [
    "a phrase ending harmo lacks",
    { kind: null, is_found: false, engine_kind: null, is_ranked_first: false },
    "The expert marks a phrase ending here; no reading harmo offers two bars on ends a phrase within a quarter note of it.",
  ],
];

test.each(CASES)("the hover text of %s says what each reading has", (_, extra, hint) => {
  expect(hintOf(extra)).toBe(hint);
});

test.each(CASES)("the hover text of %s is well formed", (_, extra) => {
  expect(sentenceFaults(hintOf(extra))).toEqual([]);
});
