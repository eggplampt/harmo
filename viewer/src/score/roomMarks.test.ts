import { expect, test } from "vitest";
import { roomMarks, withRoomMarks, withoutHarmonyMarks } from "./roomMarks";

const MEI =
  '<staffGrp><staffDef n="1"/><staffDef n="2"/></staffGrp>' +
  '<measure><note xml:id="a"/><note xml:id="b"/></measure>' +
  '<measure><note xml:id="c"/></measure>';

const timemap = [
  { qstamp: 0, on: ["a"] },
  { qstamp: 1, restsOn: ["r"] },
  { qstamp: 2, on: ["c"] },
];

test("a room is marked on the note that begins at its time", () => {
  expect(roomMarks(timemap, [0, 1, 2], [{ time: 2, width: 50 }])).toEqual([
    { noteId: "c", width: 50 },
  ]);
});

test("a room where only a rest begins is marked on the rest", () => {
  expect(roomMarks(timemap, [0, 1, 2], [{ time: 1, width: 50 }])[0]?.noteId).toBe("r");
});

test("a time that differs from a note's by rounding still finds the note", () => {
  expect(roomMarks(timemap, [0, 1, 2], [{ time: 2.00000000001, width: 50 }])).toHaveLength(1);
});

test("a room where nothing begins is left out", () => {
  expect(roomMarks(timemap, [0, 1, 2], [{ time: 1.5, width: 50 }])).toEqual([]);
});

test("a mark is written at the end of its note's measure, under the lowest staff", () => {
  const marked = withRoomMarks(MEI, [{ noteId: "a", width: 20 }]);
  expect(marked).toContain(
    '<note xml:id="b"/><harm startid="#a" staff="2" place="below"><rend halign="left">0000</rend></harm></measure>',
  );
});

test("a wider room is marked with a longer text", () => {
  const texts = [20, 120].map(
    (width) => /<rend[^>]*>(0+)</.exec(withRoomMarks(MEI, [{ noteId: "c", width }]))![1]!.length,
  );
  expect(texts[1]).toBeGreaterThan(texts[0]!);
});

test("a mark for a note that the score does not have is left out", () => {
  expect(withRoomMarks(MEI, [{ noteId: "missing", width: 20 }])).toBe(MEI);
});

test("the score's own chord symbols and analysis labels are removed", () => {
  const labelled = '<measure><harm tstamp="1">V7</harm><note/><harm startid="#x"/></measure>';
  expect(withoutHarmonyMarks(labelled)).toBe("<measure><note/></measure>");
});
