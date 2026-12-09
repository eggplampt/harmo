import { expect, test } from "vitest";
import { countWords, listWords, withArticle } from "./grammar";

test.each([
  [["A"], "A"],
  [["A", "B"], "A and B"],
  [["A", "B", "C"], "A, B and C"],
])("the items %j are joined as in a sentence", (items, text) => {
  expect(listWords(items)).toBe(text);
});

test("items after a negative are joined with or", () => {
  expect(listWords(["A♭", "E♭", "B"], "or")).toBe("A♭, E♭ or B");
});

test.each([
  [1, "1 bar"],
  [2, "2 bars"],
  [0, "0 bars"],
])("a count of %i takes the noun in the right number", (count, text) => {
  expect(countWords(count, "bar")).toBe(text);
});

test.each([
  ["imperfect authentic cadence", "an imperfect authentic cadence"],
  ["half cadence", "a half cadence"],
])("%s takes the right article", (words, text) => {
  expect(withArticle(words)).toBe(text);
});
