import { expect, test } from "vitest";
import type { Analyst, Difference } from "../expertDocument";
import { analysis, reading, segment } from "../testing/documentBuilders";
import { sentenceFaults } from "../testing/sentenceFaults";
import { differenceBox } from "./expertDifferenceBox";

const document = analysis([segment(0, 4, "I"), segment(4, 8, "V")]);

function hintOf(extra: Partial<Difference>, name = "main"): string {
  const labels = [{ start: 4, end: 8, reading: reading("G", "V7") }];
  const difference = { start: 4, end: 8, credit: null, offered: false, key_differs: false };
  const analyst: Analyst = { name, labels, differences: [] };
  return differenceBox({ ...difference, ...extra }, analyst, document).hint;
}

const READINGS = "The expert reads V7 in G; harmo's reading ranked first is V in G.";
const COUNTED_EQUIVALENT =
  "The strict measure (full) counts harmo wrong here, and the measure that allows such equivalents (full eq) counts it right.";

const CREDITS: [string, string][] = [
  [
    "seventh",
    "they differ only in whether they name the chord's seventh, which sounds for only part of the chord",
  ],
  [
    "inversion",
    "they name the same chord with a different note of it in the bass, as the bass moves",
  ],
  [
    "applied",
    "one writes the chord as leading to another key's tonic, as V/V in C, and the other writes it in that key, as V in G",
  ],
  [
    "tonicization",
    "one hears a brief turn toward another key (a tonicization), and the other a short change into it (a modulation)",
  ],
  [
    "rootless",
    "one names a dominant seventh chord whose root is silent, and the other the leading-tone chord that its sounding notes form",
  ],
  ["pedal", "they differ only in how they name the chords above a held bass note (a pedal)"],
  [
    "bass",
    "they name the same chord with different bass notes, since the lowest note changes while the chord lasts",
  ],
  [
    "detail",
    "one names a brief passing or neighbouring chord, and the other only the chord around it",
  ],
  [
    "six-four",
    "one names a cadential six-four, which decorates the dominant, as I64 and the other as V",
  ],
  [
    "dominant",
    "one names the dominant chord V and the other the leading-tone chord vii°, which do the same job",
  ],
  ["timing", "harmo gives the expert's label within an eighth note of where the expert places it"],
  ["exact", "they name the same chord in the same key"],
  ["unheard-of", "they differ only in how they are written"],
];

test.each(CREDITS)("an equivalence of the %s kind is explained in full", (credit, words) => {
  expect(hintOf({ credit })).toBe(
    `${READINGS} The two count as equivalent: ${words}. ${COUNTED_EQUIVALENT}`,
  );
});

test.each(CREDITS)("the hover text of an equivalence of the %s kind is well formed", (credit) => {
  expect(sentenceFaults(hintOf({ credit, offered: true }))).toEqual([]);
});

const KINDS: [string, Partial<Difference>, string][] = [
  [
    "a numeral that differs",
    {},
    "The Roman numeral differs, and the expert's reading is not among harmo's close alternatives.",
  ],
  [
    "a key that differs",
    { key_differs: true },
    "The key differs, and the expert's reading is not among harmo's close alternatives.",
  ],
  [
    "an alternative",
    { offered: true },
    "The Roman numeral differs, but the expert's reading is among harmo's close alternatives.",
  ],
];

const COUNTED_WRONG = "Both measures of accuracy (full and full eq) count harmo wrong here.";

test.each(KINDS)("the hover text of %s says how it counts", (_, extra, verdict) => {
  expect(hintOf(extra)).toBe(`${READINGS} ${verdict} ${COUNTED_WRONG}`);
});

test.each(KINDS)("the hover text of %s is well formed", (_, extra) => {
  expect(sentenceFaults(hintOf(extra))).toEqual([]);
});

test("a second expert is named as an expert", () => {
  expect(hintOf({}, "BCMH").startsWith("Expert BCMH reads V7 in G;")).toBe(true);
});
