import { expect, test } from "vitest";
import { listeningOf } from "../listening/listening";
import { chorale001 } from "../testing/chorale001";
import { heldKeysAt, keyBandsOf, keyStretchesAt, shownKeyOf } from "./heldKeys";

const listening = listeningOf(chorale001)!;
const heard = (slice: number) => ({ listening, slice });

test("a stretch of the committed key is not known before the slice that tells of it", () => {
  expect(keyStretchesAt(chorale001, heard(51)).map((stretch) => stretch.start)).toEqual([0, 39]);
});

test("the last stretch known lasts up to the music heard", () => {
  expect(keyStretchesAt(chorale001, heard(51)).at(-1)?.end).toBe(42);
});

test("a stretch keeps the key that leads in it", () => {
  expect(keyStretchesAt(chorale001, heard(51)).at(-1)).toMatchObject({ key: "G", leading: "C" });
});

test("neighbouring stretches of one committed key make one band", () => {
  expect(keyBandsOf(keyStretchesAt(chorale001, heard(51)))).toMatchObject([
    { start: 0, end: 42, key: "G" },
  ]);
});

test("a change of the committed key begins a band", () => {
  const bands = keyBandsOf(keyStretchesAt(chorale001, heard(57)));
  expect(bands.map((band) => [band.start, band.key])).toEqual([
    [0, "G"],
    [40, "C"],
    [43, "G"],
  ]);
});

test("a chord is shown in the committed key of its band, whatever key its reading names", () => {
  const segment = listening.held[51]!.find((held) => held.start === 39)!;
  expect([segment.reading.key, shownKeyOf(heldKeysAt(chorale001, heard(51)), segment)]).toEqual([
    "C",
    "G",
  ]);
});
