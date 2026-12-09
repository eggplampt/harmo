import { describe, expect, it } from "vitest";
import { notesOutsideKey } from "./keyMembership";

describe("notesOutsideKey", () => {
  it("counts the leading tone of a minor key as belonging to it", () => {
    expect(notesOutsideKey(["A#"], "b")).toEqual([]);
  });

  it("counts the raised sixth of a minor key as belonging to it", () => {
    expect(notesOutsideKey(["F#", "G#"], "a")).toEqual([]);
  });

  it("keeps a lowered degree of a minor key outside it", () => {
    expect(notesOutsideKey(["Bb"], "b")).toEqual(["Bb"]);
  });

  it("reads a minor key with flats in its name", () => {
    expect(notesOutsideKey(["A"], "bb")).toEqual([]);
  });

  it("keeps every note found outside a major key", () => {
    expect(notesOutsideKey(["A#"], "D")).toEqual(["A#"]);
  });
});
