import { expect, test } from "vitest";
import { answerWords } from "./explanationQuestions";
import type { ExplanationInput } from "./explanationTypes";

const INPUT: ExplanationInput = {
  offers: [],
  inspected: 0,
  beatOf: (time) => ({ measure: String(Math.floor(time / 4) + 1), beat: 1 + (time % 4) }),
  measureOf: () => "1",
};

test.each([
  ["bass", "0", "root position"],
  ["bass", "1", "first inversion"],
  ["key", "b", "in b"],
  ["seventh", "seventh", "with the seventh"],
  ["chord", "Bb", "B♭ chord"],
  ["change", "5", "from m. 2, beat 2"],
] as const)("words the %s answer %s as %s", (kind, value, words) => {
  expect(answerWords(INPUT, kind, value)).toBe(words);
});
