import { expect, test } from "vitest";
import { sentenceFaults } from "../testing/sentenceFaults";
import { heldRulesNote } from "./droppedWords";

test("the note on the rules of a reading heard at the time names how far the listener had heard", () => {
  expect(heldRulesNote("m. 110, beat 2")).toContain(
    "when the listener had heard up to m. 110, beat 2:",
  );
});

test("the note on the rules of a reading heard at the time is well formed", () => {
  expect(sentenceFaults(heldRulesNote("m. 110, beat 2"))).toEqual([]);
});
