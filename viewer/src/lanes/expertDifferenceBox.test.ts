import { expect, test } from "vitest";
import type { Analyst, Difference } from "../expertDocument";
import { analysis, reading, segment } from "../testing/documentBuilders";
import { sentenceFaults } from "../testing/sentenceFaults";
import { differenceBox } from "./expertDifferenceBox";

const document = analysis([segment(0, 4, "I"), segment(4, 8, "V")]);

function hintOf(extra: Partial<Difference>, name = "main"): string {
  const labels = [{ start: 4, end: 8, reading: reading("G", "V7") }];
  const difference: Difference = {
    start: 4,
    end: 8,
    verdict: "unexplained",
    reason: "unexplained-chord",
    acceptable_offered: false,
  };
  const analyst: Analyst = { name, labels, differences: [] };
  return differenceBox({ ...difference, ...extra }, analyst, document).hint;
}

const READINGS = "The expert reads V7 in G; harmo's reading ranked first is V in G.";
const NONE_OFFERED =
  "None of the readings harmo offers here is right, written differently or defensible.";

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
  ["unheard-of", "they differ only in how they are written"],
];

const rewritten = (reason: string): Partial<Difference> => ({
  verdict: "written differently",
  reason,
});

test.each(CREDITS)(
  "a label written differently by the %s equivalence is explained",
  (reason, words) => {
    expect(hintOf(rewritten(reason))).toBe(
      `${READINGS} It is written differently: ${words}. ${NONE_OFFERED}`,
    );
  },
);

test.each(CREDITS)("the hover text of the %s equivalence is well formed", (reason) => {
  expect(sentenceFaults(hintOf({ ...rewritten(reason), acceptable_offered: true }))).toEqual([]);
});

const REASONS: [string, Partial<Difference>, string][] = [
  [
    "a chord that differs unexplained",
    {},
    "It is unexplained: the chord differs in a way that no rule accounts for.",
  ],
  [
    "a key that differs unexplained",
    { reason: "unexplained-key" },
    "It is unexplained: the key differs in a way that no rule accounts for.",
  ],
  [
    "a change of key placed elsewhere",
    { verdict: "defensible", reason: "key-placement" },
    "It is defensible: it names the expert's chord in a key that the expert changes to or from nearby, so that the two place the change of key at different chords.",
  ],
  [
    "another bass",
    { verdict: "defensible", reason: "chord-bass" },
    "It is defensible: it names the expert's chord over another bass, the lowest note sounding.",
  ],
];

test.each(REASONS)("the hover text of %s says its verdict and why", (_, extra, verdict) => {
  expect(hintOf(extra)).toBe(`${READINGS} ${verdict} ${NONE_OFFERED}`);
});

test.each(REASONS)("the hover text of %s is well formed", (_, extra) => {
  expect(sentenceFaults(hintOf(extra))).toEqual([]);
});

test("the hover text says when an acceptable reading is offered", () => {
  expect(hintOf({ acceptable_offered: true })).toContain(
    "Among the readings harmo offers here, one is right, written differently or defensible.",
  );
});

test("a second expert is named as an expert", () => {
  expect(hintOf({}, "BCMH").startsWith("Expert BCMH reads V7 in G;")).toBe(true);
});
