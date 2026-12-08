import { expect, test } from "vitest";
import {
  analysis,
  cadence,
  offer,
  phraseEnding,
  reading,
  segment,
} from "../testing/documentBuilders";
import { cadenceLane } from "./cadenceLane";
import { keyLane, keyWords } from "./keyLane";
import { mergeAdjacent, packRows } from "./lane";
import { END_OF_PIECE, laneContentsAt } from "./laneContentsAt";
import { otherReadingsLane } from "./otherReadingsLane";
import { phraseLane } from "./phraseLane";
import { readingLane } from "./readingLane";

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

test("the reading lane has a box per span, labelled with its Roman numeral", () => {
  expect(readingLane(document).rows[0]?.map((box) => box.label)).toEqual(["I", "V7/IV", "IV"]);
});

test("an interpretive span is marked uncertain", () => {
  expect(readingLane(document).rows[0]?.map((box) => box.uncertain)).toEqual([false, true, false]);
});

test("other readings leave out the span's own and name the key when it differs", () => {
  const labels = otherReadingsLane(document).rows.map((row) => row.map((box) => box.label));
  expect(labels).toEqual([["C: V7"], ["I"]]);
});

test("another reading is fainter the further behind it stands", () => {
  const closeness = otherReadingsLane(document).rows.map((row) => row[0]?.closeness);
  expect(closeness).toEqual([1, 0.65]);
});

test("another reading selects its place among the readings offered", () => {
  expect(otherReadingsLane(document).rows[1]?.[0]?.selection).toEqual({
    kind: "reading",
    span: 1,
    offer: 2,
  });
});

test("a reading that divides the music differently is dashed and says so in plain words", () => {
  const detail = { segmentation: "coarser" as const, role: "" };
  const spans = [
    segment(0, 1, "I", { offered: { beam_slice: 0, joint: [offer("G", "V", 0.5, { detail })] } }),
  ];
  expect(otherReadingsLane(analysis(spans)).rows[0]?.[0]).toMatchObject({
    texture: "dashed",
    hint: "V in G, 0.5 behind, heard as one longer chord that takes in this one",
  });
});

test("consecutive spans in one key make one band", () => {
  expect(keyLane(document).rows[0]).toMatchObject([{ start: 0, end: 8, label: "G major" }]);
});

test("where the key is open the rival key is shown hatched beside it", () => {
  expect(keyLane(document).rows[1]).toMatchObject([
    { start: 4, end: 5, label: "or C", texture: "hatched", uncertain: true },
  ]);
});

test("a lower-case key name is a minor key", () => {
  expect(keyWords("f#")).toBe("F# minor");
});

test("a cadence runs from its first chord through the chord it arrives on", () => {
  expect(cadenceLane(document).rows[0]).toMatchObject([
    { start: 0, end: 6, mark: 5, label: "PAC in G" },
  ]);
});

test("a phrase runs from the end of the phrase before it to the end of its last chord", () => {
  const boxes = phraseLane(document).rows[0]?.map((box) => [box.start, box.end, box.mark]);
  expect(boxes).toEqual([
    [0, 6, 5],
    [6, 8, 7],
  ]);
});

test("at the end of the piece every lane shows all its boxes", () => {
  const counts = laneContentsAt(document, END_OF_PIECE).map((lane) => lane.rows.flat().length);
  expect(counts).toEqual([2, 1, 2, 3, 2]);
});

test("before the playhead reaches a span, the span is not shown", () => {
  const readings = laneContentsAt(document, 4.5).find((lane) => lane.id === "reading");
  expect(readings?.rows[0]?.map((box) => [box.label, box.end])).toEqual([
    ["I", 4],
    ["V7/IV", 4.5],
  ]);
});

test("a cadence is not shown before its arrival is heard", () => {
  expect(
    laneContentsAt(document, 4.5)
      .find((lane) => lane.id === "cadences")
      ?.rows.flat(),
  ).toEqual([]);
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
