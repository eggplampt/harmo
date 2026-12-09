import { expect, test } from "vitest";
import type { Difference, ExpertCadence, ExpertDocument } from "../expertDocument";
import { analysis, reading, segment } from "../testing/documentBuilders";
import { expertCadenceBoxes } from "./expertCadenceBoxes";
import { differenceBox, differenceLook } from "./expertDifferenceBox";
import { besideExpert, expertLanes } from "./expertLane";
import { laneContentsAt } from "./laneContentsAt";

const document = analysis([segment(0, 4, "I"), segment(4, 8, "V")]);

function difference(extra: Partial<Difference> = {}): Difference {
  return {
    start: 4,
    end: 8,
    verdict: "unexplained",
    reason: "unexplained-chord",
    acceptable_offered: false,
    ...extra,
  };
}

function label(start: number, end: number, key: string, figure: string) {
  return { start, end, reading: reading(key, figure) };
}

function cadence(extra: Partial<ExpertCadence> = {}): ExpertCadence {
  return { time: 4, kind: "PAC", key: "G", is_found: true, engine_kind: "PAC", ...extra };
}

/** An expert document with one analyst, who reads I then IV in G where the reading ranked first at the end has I then V. */
function expert(extra: Partial<ExpertDocument> = {}): ExpertDocument {
  const labels = [label(0, 4, "G", "I"), label(4, 8, "G", "IV")];
  return {
    piece: "piece",
    analysts: [{ name: "main", labels, differences: [difference()] }],
    cadences: null,
    ...extra,
  };
}

const rowLabels = (document_: ExpertDocument, row: number) =>
  expertLanes(document_, document)[0]!.rows[row]!.map((box) => box.label);

test("there is one lane per expert", () => {
  const second = { name: "BCMH", labels: [], differences: [] };
  const two = expert({ analysts: [...expert().analysts, second] });
  expect(expertLanes(two, document).map((lane) => lane.note?.split(" · ")[0])).toEqual([
    "main analysis",
    "expert BCMH",
  ]);
});

test("neighbouring expert labels in one key share a key band", () => {
  expect(rowLabels(expert(), 0)).toEqual(["G"]);
});

test("each expert label shows its Roman numeral", () => {
  expect(rowLabels(expert(), 1)).toEqual(["I", "IV"]);
});

test("a difference is marked under the expert label it concerns", () => {
  expect(expertLanes(expert(), document)[0]!.rows[2]).toMatchObject([
    { start: 4, end: 8, label: "≠", look: "unexplained" },
  ]);
});

test("a label written differently looks so, whatever is offered", () => {
  const rewritten = difference({
    verdict: "written differently",
    reason: "seventh",
    acceptable_offered: true,
  });
  expect(differenceLook(rewritten)).toBe("rewritten");
});

test("an unexplained label beside an acceptable reading offered looks apart", () => {
  expect(differenceLook(difference({ acceptable_offered: true }))).toBe("unexplained-offered");
});

test("the hint of a difference names both readings", () => {
  const box = differenceBox(difference(), expert().analysts[0]!, document);
  expect(box.hint).toContain("The expert reads IV in G; harmo's reading ranked first is V in G.");
});

test("a difference names its verdict where there is room", () => {
  const box = differenceBox(difference({ verdict: "defensible" }), expert().analysts[0]!, document);
  expect(box.longLabel).toBe("~ defensible");
});

test("the expert's cadences take the first row of the main expert's lane", () => {
  const labeled = expert({ cadences: { are_phrase_endings: false, labels: [cadence()] } });
  expect(rowLabels(labeled, 0)).toEqual(["PAC"]);
});

test("a cadence that the reading ranked first at the end lacks is marked", () => {
  const missed = cadence({ is_found: false, engine_kind: null });
  const labeled = expert({ cadences: { are_phrase_endings: false, labels: [missed] } });
  expect(expertCadenceBoxes(labeled)).toMatchObject([
    { label: "PAC ≠", look: "expert-cadence-missed" },
  ]);
});

test("a cadence that the reading ranked first at the end has with another type is marked", () => {
  const other = cadence({ engine_kind: "IAC" });
  const labeled = expert({ cadences: { are_phrase_endings: false, labels: [other] } });
  expect(expertCadenceBoxes(labeled)[0]!.longLabel).toBe("PAC in G ≠ harmo: IAC");
});

test("a phrase ending that the reading ranked first at the end has is not marked", () => {
  const ending = cadence({ kind: null, engine_kind: null });
  const labeled = expert({ cadences: { are_phrase_endings: true, labels: [ending] } });
  expect(expertCadenceBoxes(labeled)).toMatchObject([{ label: "ending", look: "expert-cadence" }]);
});

test("the expert lanes stand above the Roman numerals", () => {
  const lanes = besideExpert(laneContentsAt(document, undefined), expertLanes(expert(), document));
  expect(lanes.map((lane) => lane.id)).toEqual([
    "phrases",
    "cadences",
    "key",
    "chords",
    "expert",
    "numerals",
  ]);
});

test("beside an expert lane every other lane is named as harmo's", () => {
  const lanes = besideExpert(laneContentsAt(document, undefined), expertLanes(expert(), document));
  const others = lanes.filter((lane) => lane.id !== "expert");
  expect(others.every((lane) => lane.note?.startsWith("harmo"))).toBe(true);
});

test("without an expert the lanes are unchanged", () => {
  const lanes = laneContentsAt(document, undefined);
  expect(besideExpert(lanes, [])).toBe(lanes);
});

/** An analyst who reads G, two labels in D, and G again, with the labels in D as a tonicization of V. */
function expertWithTurn(): ExpertDocument {
  const labels = [label(0, 2, "G", "I"), label(2, 6, "D", "V7"), label(6, 8, "G", "I")];
  const turn = { start: 2, end: 6, home: "G", key: "D", degree: "V", is_key_area: true };
  const analyst = { name: "main", labels, tonicizations: [turn], differences: [] };
  return expert({ analysts: [analyst] });
}

test("the band of the key around an expert's tonicization goes on across it", () => {
  expect(expertLanes(expertWithTurn(), document)[0]!.rows[0]).toMatchObject([
    { start: 0, end: 8, label: "G" },
  ]);
});

test("an expert's tonicization is drawn inside the key band, labelled with its degree", () => {
  const lane = expertLanes(expertWithTurn(), document)[0]!;
  expect(lane.rows[lane.nestedRow!]).toMatchObject([
    { start: 2, end: 6, label: "→ V", look: "expert-nested" },
  ]);
});

test("an expert lane without tonicizations has no row for them", () => {
  expect(expertLanes(expert(), document)[0]!.nestedRow).toBeUndefined();
});
