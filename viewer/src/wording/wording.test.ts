import { expect, test } from "vitest";
import {
  analysis,
  cadence,
  offer,
  phraseEnding,
  reading,
  segment,
} from "../testing/documentBuilders";
import { droppedWords } from "./droppedWords";
import { phraseFavourWords } from "./phraseFavourWords";
import { gapWords, readingBeside, readingInKey } from "./readingWords";
import { cadenceStatusSentence, readingStatusSentence } from "./statusSentence";

test("a reading is named with its key", () => {
  expect(readingInKey(reading("G", "V7/IV"))).toBe("V7/IV in G");
});

test("beside a reading in the same key, a reading is named by its numeral alone", () => {
  expect(readingBeside(reading("G", "I"), "G")).toBe("I");
});

test("beside a reading in another key, a reading names its key first", () => {
  expect(readingBeside(reading("C", "V7"), "G")).toBe("C: V7");
});

test("the strongest reading is called the closest", () => {
  expect(gapWords(0)).toBe("closest");
});

test("a reading dropped for want of room says that stronger readings filled the list", () => {
  const words = droppedWords({ time: 43, measure: "16", last_rank: 50, cause: "beam_width" });
  expect(words).toBe(
    "Dropped at m. 16: stronger readings filled the list of readings the listener keeps in mind.",
  );
});

test("an ending with no cadence, fermata or gap is placed by length and parallelism", () => {
  const trace = [
    { rule: "phrase.gap", found: "", score: -0.5 },
    { rule: "phrase.length", found: "", score: 0.2 },
  ];
  expect(phraseFavourWords(phraseEnding(8, { trace }))).toBe("length and parallelism");
});

test("an ending names everything that favours it", () => {
  const trace = [
    { rule: "phrase.cadence", found: "", score: 3 },
    { rule: "phrase.fermata", found: "", score: 3 },
  ];
  const ending = phraseEnding(8, { trace, cadence: { kind: "PAC", key: "G" } });
  expect(phraseFavourWords(ending)).toBe("PAC in G, fermata");
});

test("an interpretive span names the readings it is open between", () => {
  const joint = [offer("C", "V7", 0), offer("G", "V7/IV", 0.1), offer("G", "vi", 1.6)];
  const span = segment(0, 1, "V7/IV", {
    status: "Interpretive",
    offered: { beam_slice: 0, joint },
  });
  expect(readingStatusSentence(analysis([span]), span)).toBe(
    "Open to interpretation: these Roman-numeral readings are close: V7/IV in G, V7 in C.",
  );
});

test("an interpretive cadence names its nearest alternative", () => {
  const alternatives = [{ cadence: null, score_gap: 0.8, within_reading: false, trace: [] }];
  const sentence = cadenceStatusSentence(cadence(4, 2, { status: "Interpretive", alternatives }));
  expect(sentence).toBe("Open to interpretation: another reading of this arrival is no cadence.");
});
