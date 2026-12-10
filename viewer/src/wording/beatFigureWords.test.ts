import { expect, test } from "vitest";
import type { ChordOffer } from "../analysisDocument";
import { reading } from "../testing/documentBuilders";
import { sentenceFaults } from "../testing/sentenceFaults";
import {
  BEAT_FIGURE_MEANING,
  ROOTLESS_MEANING,
  WITHOUT_SEVENTH_MEANING,
  beatFigureHint,
  beatFigureSentence,
} from "./beatFigureWords";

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

/** A dominant seventh in C over D, whose root is silent, named as the leading-tone triad. */
const rootless: ChordOffer = {
  chord: "Bo",
  inversion: 1,
  heard_at_beat: false,
  rootless: true,
  heard_as: reading("C", "viio6", { chord: "Bo", root: "B", quality: "o", inversion: 1 }),
  shortfall: 0,
  held_by: reading("C", "V43", { chord: "G7", root: "G", quality: "Mm7", inversion: 2 }),
  trace: [],
};

test("the hover text of another spelling of the dominant names it and the reading it renames", () => {
  expect(beatFigureHint(rootless)).toBe(
    "viio6 in C: V43 in C named the other way, since the root of the dominant does not sound now",
  );
});

/** A dominant seventh in C over B whose seventh is silent, offered as its triad. */
const triad: ChordOffer = {
  chord: "GM",
  inversion: 1,
  heard_at_beat: false,
  without_seventh: true,
  heard_as: reading("C", "V6", { chord: "GM", root: "G", quality: "M", inversion: 1 }),
  shortfall: 0,
  held_by: reading("C", "V65", { chord: "G7", root: "G", quality: "Mm7", inversion: 1 }),
  trace: [],
};

test("the hover text of a triad without its seventh names it and the reading it comes from", () => {
  expect(beatFigureHint(triad)).toBe(
    "V6 in C: V65 in C without its seventh, which does not sound now",
  );
});

test.each([
  ["what the figure heard at the beat is", BEAT_FIGURE_MEANING],
  ["how a figure heard at the beat relates to its harmony", beatFigureSentence(figure)],
  ["why the dominant has two names", ROOTLESS_MEANING],
  ["how another spelling of the dominant relates to its reading", beatFigureSentence(rootless)],
  ["why a chord is offered without its seventh", WITHOUT_SEVENTH_MEANING],
  ["how a triad without its seventh relates to its reading", beatFigureSentence(triad)],
])("%s is well formed", (_, said) => {
  expect(sentenceFaults(said)).toEqual([]);
});
