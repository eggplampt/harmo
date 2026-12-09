import { expect, test } from "vitest";
import type { CadencePlace, OfferedMark, Place } from "../analysisDocument";
import { analysis } from "../testing/documentBuilders";
import { cadenceLane } from "./cadenceLane";
import { offeredBoxes } from "./offeredBoxes";
import { phraseLane } from "./phraseLane";

const heard = {
  heard_by: [{ rank: 2, key: "G", figure: "V", score_gap: 0.4 }],
  heard: { slice: 6, time: 6, measure: "2" },
  in_top: false,
};
const halfCadence: OfferedMark<CadencePlace> = {
  kind: "HC",
  key: "G",
  slice: 3,
  time: 3,
  measure: "1",
  ...heard,
};
const ending: OfferedMark<Place> = { slice: 3, time: 3, measure: "1", ...heard };
const document = analysis([], {
  cadences: { top: [], only_held_at_moment: [], only_in_top: [], offered: [halfCadence] },
  phrases: { top: [], only_held_at_moment: [], only_in_top: [], offered: [ending] },
});

test("a cadence that another offered reading hears is a secondary mark in its own look", () => {
  expect(cadenceLane(document, undefined).rows.flat()[0]).toMatchObject({
    label: "or HC in G",
    look: "offered",
    selection: { kind: "offeredCadence", mark: 0 },
  });
});

test("the hover text of an offered mark names the reading that hears it", () => {
  expect(offeredBoxes(document, undefined).cadences[0]!.hint).toBe(
    "Another hearing: a half cadence in G at m. 1, heard by the second reading there, V in G.",
  );
});

test("a phrase ending that another offered reading hears is shown below the phrases", () => {
  expect(phraseLane(document, undefined).rows[1]![0]).toMatchObject({
    label: "or end",
    look: "offered",
  });
});
