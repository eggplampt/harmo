import { expect, test } from "vitest";
import { reading } from "../testing/documentBuilders";
import { functionHeading } from "./explanationOtherChord";

test.each([
  ["V7", "Mm7", "dominant seventh"],
  ["V7/V", "Mm7", "dominant seventh of the dominant"],
  ["viio7/V", "o7", "leading-tone seventh chord of the dominant"],
  ["viio7", "o7", "leading-tone seventh chord"],
  ["I64", "M", "tonic six-four"],
])("heads a question about %s as the %s", (figure, quality, words) => {
  const inversion = figure.endsWith("64") ? 2 : 0;
  expect(functionHeading(reading("C", figure, { quality, inversion }))).toBe(words);
});
