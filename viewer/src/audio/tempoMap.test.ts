import { expect, test } from "vitest";
import { DEFAULT_TEMPO, quartersAt, secondsAt, tempoAt, tempoMapOf } from "./tempoMap";

const changing = tempoMapOf([
  { start: 0, quarters_per_minute: 60 },
  { start: 8, quarters_per_minute: 120 },
]);

test("a score without tempos is played at the default tempo", () => {
  expect(tempoAt(tempoMapOf([]), 12)).toBe(DEFAULT_TEMPO);
});

test("at 60 quarter notes a minute a quarter note takes a second", () => {
  expect(secondsAt(changing, 4)).toBe(4);
});

test("the time after a change of tempo counts the music before it at the earlier tempo", () => {
  expect(secondsAt(changing, 10)).toBe(9);
});

test("seconds are turned back into the time of the score across a change of tempo", () => {
  expect(quartersAt(changing, 9)).toBe(10);
});

test("the first tempo also holds for the music before its mark", () => {
  expect(tempoAt(tempoMapOf([{ start: 4, quarters_per_minute: 72 }]), 0)).toBe(72);
});

test("the tempo in force is the last one marked", () => {
  expect(tempoAt(changing, 8)).toBe(120);
});
