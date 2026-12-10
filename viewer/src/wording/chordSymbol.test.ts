import { expect, test } from "vitest";
import type { Reading } from "../analysisDocument";
import { chordSymbol, chordWords, fifthsOf, isBassOf, noteNameOf } from "./chordSymbol";

const chord = (root: string, quality: string, inversion = 0): Reading => ({
  key: "C",
  figure: "?",
  chord: `${root}${quality}`,
  root,
  quality,
  inversion,
});

test("a major triad in root position is named by its root alone", () => {
  expect(chordSymbol(chord("Bb", "M"))).toBe("Bb");
});

test("a dominant seventh adds 7 to the root", () => {
  expect(chordSymbol(chord("G", "Mm7"))).toBe("G7");
});

test("an inverted chord names its bass after a slash", () => {
  expect(chordSymbol(chord("C", "M", 1))).toBe("C/E");
});

test("the bass keeps the spelling that the root implies", () => {
  expect(chordSymbol(chord("F#", "dm7", 2))).toBe("F#ø7/C");
});

test("the third inversion of a diminished seventh has its diminished seventh in the bass", () => {
  expect(chordSymbol(chord("B", "dd7", 3))).toBe("B°7/Ab");
});

test("an augmented sixth chord is named by its kind and bass", () => {
  expect(chordSymbol(chord("F#", "Ger+6", 1))).toBe("Ger+6/Ab");
});

test("a reading without a root and quality falls back to the chord as the document names it", () => {
  expect(chordSymbol({ key: "C", figure: "V", chord: "GM", inversion: 0 })).toBe("GM");
});

test("the words name the quality and what is in the bass", () => {
  expect(chordWords(chord("G", "Mm7", 1))).toBe(
    "G dominant seventh chord, first inversion (B in the bass)",
  );
});

test("note names and places on the line of fifths convert both ways", () => {
  const names = ["Fb", "Bb", "F", "C", "B", "F#", "C##"];
  expect(names.map((name) => noteNameOf(fifthsOf(name)))).toEqual(names);
});

test("a note with its octave is the bass of a reading whose figure names it", () => {
  expect(isBassOf(chord("C", "Mm7", 2), "G3")).toBe(true);
});

test("a note is not the bass of a reading whose figure names another", () => {
  expect(isBassOf(chord("C", "Mm7", 2), "C2")).toBe(false);
});
