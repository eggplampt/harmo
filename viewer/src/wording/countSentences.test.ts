import { expect, test } from "vitest";
import { givenUpSummary, moreRulesWords, offeredNote, silentRulesSentence } from "./countSentences";

test.each([
  [1, "1 more rule was consulted and did not move the score."],
  [3, "3 more rules were consulted and did not move the score."],
])("%i silent rules are counted in agreement", (count, text) => {
  expect(silentRulesSentence(count)).toBe(text);
});

test.each([
  [1, "1 more rule with a smaller share"],
  [4, "4 more rules with a smaller share"],
])("%i folded rules are counted in agreement", (count, text) => {
  expect(moreRulesWords(count)).toBe(text);
});

test.each([
  [1, "1 reading considered here and given up"],
  [5, "5 readings considered here and given up"],
])("%i readings given up are counted in agreement", (count, text) => {
  expect(givenUpSummary(count)).toBe(text);
});

test.each([
  [1, "As they stood 1 quarter note after the chord began"],
  [2, "As they stood 2 quarter notes after the chord began"],
  [0.5, "As they stood 0.5 quarter notes after the chord began"],
])("a lag of %s quarter notes is written in agreement", (lag, start) => {
  expect(offeredNote(lag).startsWith(start)).toBe(true);
});
