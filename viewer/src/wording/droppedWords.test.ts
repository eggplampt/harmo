import { expect, test } from "vitest";
import { sentenceFaults } from "../testing/sentenceFaults";
import { heldRulesNote } from "./droppedWords";

test("the note on a held reading's rules names how far the listener had heard", () => {
  expect(heldRulesNote("m. 110, beat 2")).toContain("having heard up to m. 110, beat 2:");
});

test("the note on a held reading's rules is well formed", () => {
  expect(sentenceFaults(heldRulesNote("m. 110, beat 2"))).toEqual([]);
});
