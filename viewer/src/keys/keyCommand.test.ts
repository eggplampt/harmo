import { expect, test } from "vitest";
import { type KeyPress, keyCommand } from "./keyCommand";

const press = (key: string, extra: Partial<KeyPress> = {}): KeyPress => ({
  key,
  shiftKey: false,
  ctrlKey: false,
  metaKey: false,
  altKey: false,
  ...extra,
});
const listening = { hasSelection: false, hasPlayhead: true };
const inspecting = { hasSelection: true, hasPlayhead: true };
const withoutPlayhead = { hasSelection: true, hasPlayhead: false };

test("the right arrow moves the playhead to the next change in the notes", () => {
  expect(keyCommand(press("ArrowRight"), listening)).toEqual({
    kind: "step",
    unit: "moment",
    direction: 1,
  });
});

test("the arrows keep moving the playhead while a label is selected", () => {
  expect(keyCommand(press("ArrowLeft"), inspecting)).toEqual({
    kind: "step",
    unit: "moment",
    direction: -1,
  });
});

test("Shift with an arrow moves the playhead by a bar", () => {
  expect(keyCommand(press("ArrowLeft", { shiftKey: true }), listening)).toEqual({
    kind: "step",
    unit: "bar",
    direction: -1,
  });
});

test("the comma moves the playhead back by a chord", () => {
  expect(keyCommand(press(","), listening)).toEqual({ kind: "step", unit: "chord", direction: -1 });
});

test("a letter moves the playhead on to its landmark", () => {
  expect(keyCommand(press("c"), listening)).toEqual({
    kind: "step",
    unit: "cadence",
    direction: 1,
  });
});

test("Shift with a letter moves the playhead back to its landmark", () => {
  expect(keyCommand(press("O", { shiftKey: true }), listening)).toEqual({
    kind: "step",
    unit: "open",
    direction: -1,
  });
});

test("the down arrow opens the inspector when nothing is selected", () => {
  expect(keyCommand(press("ArrowDown"), listening)).toEqual({ kind: "inspect" });
});

test("the down arrow moves to the label beneath when a label is selected", () => {
  expect(keyCommand(press("ArrowDown"), inspecting)).toEqual({
    kind: "neighbour",
    direction: "down",
  });
});

test("Escape is left to the browser when nothing is selected", () => {
  expect(keyCommand(press("Escape"), listening)).toBeUndefined();
});

test("a key pressed with Ctrl is left to the browser", () => {
  expect(keyCommand(press("f", { ctrlKey: true }), listening)).toBeUndefined();
});

test("without a playhead the arrows move between labels", () => {
  expect(keyCommand(press("ArrowRight"), withoutPlayhead)).toEqual({
    kind: "neighbour",
    direction: "right",
  });
});

test("without a playhead the keys that move it do nothing", () => {
  expect(keyCommand(press("c"), withoutPlayhead)).toBeUndefined();
});

test("k moves the playhead on to the next key change, and back with Shift", () => {
  expect(
    [press("k"), press("K", { shiftKey: true })].map((key) => keyCommand(key, listening)),
  ).toEqual([
    { kind: "step", unit: "keyChange", direction: 1 },
    { kind: "step", unit: "keyChange", direction: -1 },
  ]);
});

test("t moves the playhead on to the next tonicization, and back with Shift", () => {
  expect(
    [press("t"), press("T", { shiftKey: true })].map((key) => keyCommand(key, listening)),
  ).toEqual([
    { kind: "step", unit: "tonicization", direction: 1 },
    { kind: "step", unit: "tonicization", direction: -1 },
  ]);
});
