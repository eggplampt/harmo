import { expect, test } from "vitest";
import type { FoundNote, RuleFinding } from "../analysisDocument";
import { reading } from "../testing/documentBuilders";
import { noteFigure, oneFindingEachNote } from "./explanationFigures";
import type { Located } from "./explanationTypes";

function note(name: string, midi: number, role: string): FoundNote {
  return { slice: 0, name, midi, onset: 0, part: 0, melody: false, role };
}

function finding(notes: FoundNote[], slice = 0): RuleFinding {
  const conditions = [{ name: "arrival_figure", bears: "for" as const }];
  return {
    rule: "chord.ornamental_dissonance",
    kind: "nonchord_tone",
    slice,
    found_notes: notes,
    conditions,
    raw: 1,
    weighted: 1,
  };
}

function located(found: RuleFinding): Located {
  return {
    finding: found,
    source: { kind: "finding", offer: 0, finding: found.slice ?? 0 },
    reading: reading("C", "I"),
  };
}

test("a figure whose target is not found names no target", () => {
  expect(noteFigure(finding([note("Eb4", 63, "nonchord")])).words).toBe(
    "leans on the new bass and resolves by step",
  );
});

test("a note found in several slices keeps the finding that names its target", () => {
  const bare = located(finding([note("Eb4", 63, "nonchord")], 0));
  const aimed = located(finding([note("Eb4", 63, "nonchord"), note("D4", 62, "step_to")], 1));
  expect(oneFindingEachNote([bare, aimed])).toEqual([aimed]);
});
