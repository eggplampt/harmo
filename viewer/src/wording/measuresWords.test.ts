import { expect, test } from "vitest";
import { measureRangeWords, measuresWords } from "./measuresWords";

test.each([
  [["5"], "m. 5"],
  [["89", "88"], "mm. 88 and 89"],
  [["5", "6", "7", "8"], "mm. 5–8"],
  [["3", "5", "7", "8", "9"], "mm. 3, 5 and 7–9"],
  [["9", "10", "9"], "mm. 9 and 10"],
  [["12", "12a"], "mm. 12 and 12a"],
])("names measures %j as %s", (measures, words) => {
  expect(measuresWords(measures)).toBe(words);
});

test.each([
  ["5", "5", "m. 5"],
  ["5", "6", "mm. 5 and 6"],
  ["90", "115", "mm. 90–115"],
])("names the measures from %s to %s as %s", (first, last, words) => {
  expect(measureRangeWords(first, last)).toBe(words);
});
