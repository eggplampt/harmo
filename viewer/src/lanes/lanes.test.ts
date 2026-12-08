import { expect, test } from "vitest";
import {
  analysis,
  cadence,
  offer,
  phraseEnding,
  reading,
  segment,
} from "../testing/documentBuilders";
import { chorale001 } from "../testing/chorale001";
import { blockLabelNeeds } from "./labelNeeds";
import { cadenceLane } from "./cadenceLane";
import { keyLane, keyWords } from "./keyLane";
import { mergeAdjacent, packRows } from "./lane";
import type { Heard } from "./heard";
import { laneContentsAt } from "./laneContentsAt";
import { phraseLane } from "./phraseLane";
import { numeralLane } from "./numeralLane";

const open = {
  open: true,
  leading_key: "C",
  leading_reading: reading("C", "V7"),
  rival: {
    key: "G",
    reading: reading("G", "V7/IV"),
    score_gap: 0.1,
    rivalry: "scope" as const,
    parted: 4,
    parted_measure: "2",
    evidence: [],
  },
};
const contested = segment(4, 5, "V7/IV", {
  status: "Interpretive",
  key_status: open,
  offered: {
    beam_slice: 0,
    joint: [offer("C", "V7", 0), offer("G", "V7/IV", 0.1), offer("G", "I", 0.7)],
  },
});
const document = analysis([segment(0, 4, "I"), contested, segment(5, 8, "IV")], {
  cadences: { top: [cadence(5, 0)], only_held_at_moment: [], only_in_top: [] },
  phrases: { top: [phraseEnding(5), phraseEnding(7)], only_held_at_moment: [], only_in_top: [] },
});

const readings = (heard?: Heard) =>
  numeralLane(document, heard).rows.map((row) => row.map((box) => box.label));

test("the first row of the readings lane has each span's Roman numeral", () => {
  expect(readings()[0]).toEqual(["I", "V7/IV", "IV"]);
});

test("the other readings are stacked under the span, naming the key when it differs", () => {
  expect(readings().slice(1)).toEqual([["C: V7"], ["I"]]);
});

test("an open span and the readings that keep it open form one block", () => {
  const blocks = numeralLane(document, undefined).rows.map(
    (row) => row.find((box) => box.start === 4)?.block,
  );
  expect(blocks).toEqual(["first", "middle", "last"]);
});

test("the question mark sits once on the block, on the top reading", () => {
  const marks = numeralLane(document, undefined).rows.map(
    (row) => row.find((box) => box.start === 4)?.uncertain,
  );
  expect(marks).toEqual([true, false, false]);
});

test("a reading level with the best is as strong as it, and one behind it is close", () => {
  const strengths = numeralLane(document, undefined).rows.map(
    (row) => row.find((box) => box.start === 4)?.strength,
  );
  expect(strengths).toEqual(["level", "level", "close"]);
});

test("the exact gap is given on hover", () => {
  expect(numeralLane(document, undefined).rows[2]?.[0]?.hint).toBe(
    "I in G, 0.6 behind the best reading (open to interpretation: these readings are close)",
  );
});

test("another reading selects its place among the readings offered", () => {
  expect(numeralLane(document, undefined).rows[2]?.[0]?.selection).toEqual({
    kind: "reading",
    span: 1,
    offer: 2,
  });
});

test("a reading beyond the interpretive margin stays outside the block, small and grey", () => {
  const spans = [
    segment(0, 1, "I", {
      offered: { beam_slice: 0, joint: [offer("G", "I", 0), offer("G", "vi", 1.4)] },
    }),
  ];
  expect(numeralLane(analysis(spans), undefined).rows[1]?.[0]).toMatchObject({
    strength: "far",
    block: undefined,
  });
});

test("a reading that divides the music differently is outside the block and says so in plain words", () => {
  const detail = { segmentation: "coarser" as const, role: "" };
  const joint = [offer("G", "I", 0), offer("G", "V", 0.5, { detail })];
  const spans = [segment(0, 1, "I", { status: "Interpretive", offered: { beam_slice: 0, joint } })];
  expect(numeralLane(analysis(spans), undefined).rows[1]?.[0]).toMatchObject({
    block: undefined,
    strength: "far",
    texture: "dashed",
    hint: "V in G, 0.5 behind the best reading, heard as one longer chord that takes in this one",
  });
});

test("consecutive spans in one key make one band", () => {
  expect(keyLane(document, undefined).rows[0]).toMatchObject([
    { start: 0, end: 8, label: "G major" },
  ]);
});

test("where the key is open the rival key is shown hatched beside it", () => {
  expect(keyLane(document, undefined).rows[1]).toMatchObject([
    { start: 4, end: 5, label: "or C", texture: "hatched", uncertain: true },
  ]);
});

test("a lower-case key name is a minor key", () => {
  expect(keyWords("f#")).toBe("F# minor");
});

test("a cadence runs from its first chord through the chord it arrives on", () => {
  expect(cadenceLane(document, undefined).rows[0]).toMatchObject([
    { start: 0, end: 6, mark: 5, label: "PAC in G" },
  ]);
});

test("a phrase runs from the end of the phrase before it to the end of its last chord", () => {
  const boxes = phraseLane(document, undefined).rows[0]?.map((box) => [
    box.start,
    box.end,
    box.mark,
  ]);
  expect(boxes).toEqual([
    [0, 6, 5],
    [6, 8, 7],
  ]);
});

test("the lanes are named after their layers", () => {
  const names = laneContentsAt(document, undefined).map((lane) => lane.name);
  expect(names).toEqual(["Phrases", "Cadences", "Key", "Roman numerals"]);
});

test("the final view has every lane's boxes", () => {
  const counts = laneContentsAt(document, undefined).map((lane) => lane.rows.flat().length);
  expect(counts).toEqual([2, 1, 2, 5]);
});

test("overlapping boxes are packed into separate rows", () => {
  const box = (start: number, end: number) => ({
    start,
    end,
    label: "",
    hint: "",
    uncertain: false,
    texture: "plain" as const,
  });
  expect(packRows([box(0, 4), box(2, 6), box(4, 8)]).map((row) => row.length)).toEqual([2, 1]);
});

test("neighbouring boxes with different labels stay apart", () => {
  const box = (start: number, label: string) => ({
    start,
    end: start + 1,
    label,
    hint: "",
    uncertain: false,
    texture: "plain" as const,
  });
  expect(
    mergeAdjacent([box(0, "a"), box(1, "a"), box(2, "b")]).map((merged) => merged.end),
  ).toEqual([2, 3]);
});

test("only the readings joined in blocks ask for room to be read in full", () => {
  const lanes = laneContentsAt(chorale001, undefined);
  const joined = lanes
    .at(-1)!
    .rows.flat()
    .filter((box) => box.block);
  expect(blockLabelNeeds(lanes)).toHaveLength(joined.length);
});
