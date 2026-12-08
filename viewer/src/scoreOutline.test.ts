import { expect, test } from "vitest";
import { beatAt, measureAt, outlineEnd } from "./scoreOutline";
import { placeWords } from "./wording/placeWords";

const outline = {
  title: "",
  measures: [
    { number: "0", start: 0, duration: 1, beat_length: 1, first_beat: 3 },
    { number: "1", start: 1, duration: 3, beat_length: 1, first_beat: 1 },
    { number: "2", start: 4, duration: 3, beat_length: 1.5, first_beat: 1 },
  ],
};

test("a time belongs to the measure that has begun by then", () => {
  expect(measureAt(outline, 3.5)?.number).toBe("1");
});

test("a pickup measure starts on the beat it sounds", () => {
  expect(beatAt(outline.measures[0]!, 0)).toBe(3);
});

test("beats are counted in the measure's own beat length", () => {
  expect(beatAt(outline.measures[2]!, 5.5)).toBe(2);
});

test("the piece ends where its last measure ends", () => {
  expect(outlineEnd(outline)).toBe(7);
});

test("a place is named by measure and beat", () => {
  expect(placeWords({ time: 3, measure: "1" }, outline)).toBe("m. 1, beat 3");
});

test("a place off the beat keeps its fraction", () => {
  expect(placeWords({ time: 1.5, measure: "1" }, outline)).toBe("m. 1, beat 1.5");
});

test("without an outline a place is named by its measure alone", () => {
  expect(placeWords({ time: 3, measure: "7" })).toBe("m. 7");
});
