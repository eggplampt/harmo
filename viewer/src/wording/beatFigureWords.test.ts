import { expect, test } from "vitest";
import type { ChordOffer } from "../analysisDocument";
import { reading } from "../testing/documentBuilders";
import { sentenceFaults } from "../testing/sentenceFaults";
import { BEAT_FIGURE_MEANING, beatFigureHint, beatFigureSentence } from "./beatFigureWords";

/** A tonic harmony in G whose bass at the beat is D and which has a seventh there. */
const figure: ChordOffer = {
  chord: "Gmaj7",
  inversion: 2,
  heard_at_beat: true,
  heard_as: reading("G", "I43", { chord: "Gmaj7", root: "G", quality: "MM7", inversion: 2 }),
  shortfall: 0.4,
  held_by: reading("G", "I64", { chord: "GM", root: "G", quality: "M", inversion: 2 }),
  trace: [],
};

test("the hover text of a figure heard at the beat names it and the reading that holds its harmony", () => {
  expect(beatFigureHint(figure)).toBe(
    "I43 in G: the figure heard at this beat inside I64 in G, from the bass note and the seventh sounding now",
  );
});

test("a figure without its own reading is named by the reading that holds its harmony", () => {
  expect(beatFigureHint({ ...figure, heard_as: undefined })).toMatch(/^I64 in G:/);
});

test.each([
  ["what the figure heard at the beat is", BEAT_FIGURE_MEANING],
  ["how a figure heard at the beat relates to its harmony", beatFigureSentence(figure)],
])("%s is well formed", (_, said) => {
  expect(sentenceFaults(said)).toEqual([]);
});
