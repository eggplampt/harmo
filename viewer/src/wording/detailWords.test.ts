import { expect, test } from "vitest";
import type { Detail } from "../analysisDocument";
import { sentenceFaults } from "../testing/sentenceFaults";
import { detailSentence, detailWords } from "./detailWords";

type Segmentation = Detail["segmentation"];

const ROLES: Record<Segmentation, string> = {
  finer: "a shorter V (G) within the strongest reading's I (G) (passing: bass D between C and E)",
  coarser: "I (G) over a longer span that takes in the strongest reading's V (G)",
  other: "IV (G), with its boundaries placed apart from the strongest reading's ii (G)",
};

const SENTENCES: [Segmentation, string][] = [
  [
    "finer",
    "This reading hears a shorter chord within the strongest reading's chord: a shorter V (G) within the strongest reading's I (G) (passing: bass D between C and E).",
  ],
  [
    "coarser",
    "This reading hears one longer chord that takes in the strongest reading's chord: I (G) over a longer span that takes in the strongest reading's V (G).",
  ],
  [
    "other",
    "This reading places the chord changes differently from the strongest reading: IV (G), with its boundaries placed apart from the strongest reading's ii (G).",
  ],
];

const HINTS: [Segmentation, string][] = [
  ["finer", "heard as a shorter chord within the best reading's chord"],
  ["coarser", "heard as one longer chord that takes in the best reading's chord"],
  ["other", "heard with the chord changes placed differently from the best reading"],
];

const detail = (segmentation: Segmentation): Detail => ({
  segmentation,
  role: ROLES[segmentation],
});

test.each(SENTENCES)("a %s reading says how it divides the music", (segmentation, text) => {
  expect(detailSentence(detail(segmentation))).toBe(text);
});

test.each(SENTENCES)("the sentence on a %s reading is well formed", (segmentation) => {
  expect(sentenceFaults(detailSentence(detail(segmentation)))).toEqual([]);
});

test.each(HINTS)(
  "the hover text of a %s reading names the best reading it differs from",
  (segmentation, words) => {
    expect(detailWords(detail(segmentation))).toBe(words);
  },
);
