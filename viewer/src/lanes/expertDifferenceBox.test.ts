import { expect, test } from "vitest";
import type { Analyst, Difference } from "../expertDocument";
import { reading } from "../testing/documentBuilders";
import { sentenceFaults } from "../testing/sentenceFaults";
import { differenceBox } from "./expertDifferenceBox";

function hintOf(extra: Partial<Difference>, name = "main"): string {
  const labels = [{ start: 4, end: 8, reading: reading("G", "V7") }];
  const difference: Difference = {
    start: 4,
    end: 8,
    verdict: "unexplained",
    reason: "unexplained-chord",
    offered: { reading: reading("G", "V"), rank: 0 },
  };
  const analyst: Analyst = { name, labels, differences: [] };
  return differenceBox({ ...difference, ...extra }, analyst).hint;
}

const READINGS =
  "The expert reads V7 in G; the best of the readings harmo offers two bars on is V in G, the one it ranks first.";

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
    "one writes the chord relative to another key it turns toward, as V/V or I/V in C, and the other writes it in that key, as V in G, or, for a chord of the key itself, as V in C",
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
    "arpeggio",
    "they name the same chord with its root or its third in the bass, while the bass moves between the two",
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
    expect(hintOf(rewritten(reason))).toBe(`${READINGS} It is written differently: ${words}.`);
  },
);

test.each(CREDITS)("the hover text of the %s equivalence is well formed", (reason) => {
  expect(sentenceFaults(hintOf(rewritten(reason)))).toEqual([]);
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
  expect(hintOf(extra)).toBe(`${READINGS} ${verdict}`);
});

test.each(REASONS)("the hover text of %s is well formed", (_, extra) => {
  expect(sentenceFaults(hintOf(extra))).toEqual([]);
});

test("the hover text names the rank of a best reading offered after the first", () => {
  expect(hintOf({ offered: { reading: reading("G", "V"), rank: 2 } })).toContain(
    "is V in G, the one it ranks third.",
  );
});

test("the hover text says where no reading is offered", () => {
  expect(hintOf({ reason: "unread", offered: null })).toBe(
    "The expert reads V7 in G. It is unexplained: harmo gives no reading here.",
  );
});

test("a second expert is named as an expert", () => {
  expect(hintOf({}, "BCMH").startsWith("Expert BCMH reads V7 in G;")).toBe(true);
});
