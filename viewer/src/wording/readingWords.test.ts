import { expect, test } from "vitest";
import { sentenceFaults } from "../testing/sentenceFaults";
import { cadenceArrivalWords, cadenceInKeyWords, cadenceNameWords } from "./readingWords";

const KINDS: [string, string][] = [
  ["PAC", "a perfect authentic cadence in D"],
  ["IAC", "an imperfect authentic cadence in D"],
  ["HC", "a half cadence in D"],
  ["DC", "a deceptive cadence in D"],
  ["EC", "an evaded cadence in D"],
  ["PC", "a plagal cadence in D"],
];

test.each(KINDS)("a %s is named in words with the right article", (kind, words) => {
  expect(cadenceInKeyWords({ kind, key: "D" })).toBe(words);
});

test.each(KINDS)("a hover text that begins with a %s is well formed", (kind) => {
  expect(sentenceFaults(`${cadenceNameWords({ kind, key: "D" })}, arriving at m. 4.`)).toEqual([]);
});

test.each(KINDS)("the arrival of a %s begins with a capital", (kind) => {
  expect(sentenceFaults(`${cadenceArrivalWords(kind, "m. 4, beat 1")}.`)).toEqual([]);
});

test("the arrival of a cadence names its kind in full and where it arrives", () => {
  expect(cadenceArrivalWords("IAC", "m. 4, beat 1")).toBe(
    "Imperfect authentic cadence, arriving at m. 4, beat 1",
  );
});
