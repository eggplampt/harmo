import { expect, test } from "vitest";
import { keyChange } from "../testing/documentBuilders";
import { hearerGapWords, heardByWords, offeredKeyChangeWords } from "./offeredWords";

test("the readings that hear something are named by their place in the offer list", () => {
  const hearers = [
    { rank: 1, key: "C", figure: "I", score_gap: 0 },
    { rank: 3, key: "G", figure: "IV", score_gap: 0.6 },
  ];
  expect(heardByWords(hearers)).toBe(
    "heard by the first and third readings offered there (I in C and IV in G)",
  );
});

test("a reading that scores as well as the best is level with it", () => {
  expect(hearerGapWords(-0.15)).toBe("level with the best");
});

test("a key change through a pivot chord names the chord", () => {
  expect(offeredKeyChangeWords(keyChange(["C", "G"], 8, [6, "IV", "I"]))).toBe(
    "a change of key from C major to G major through the pivot chord C: IV = G: I",
  );
});
