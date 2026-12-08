import { expect, test } from "vitest";
import { hasEffect, traceByRule } from "./traceByRule";

const trace = [
  { rule: "chord.fit", weighted: 0.5 },
  { rule: "key.change", weighted: -1 },
  { rule: "chord.fit", weighted: 0.25 },
  { rule: "chord.idle", weighted: 0 },
];

test("a rule's entries are summed", () => {
  expect(traceByRule(trace).find((total) => total.rule === "chord.fit")?.total).toBe(0.75);
});

test("rules are sorted by how much they mattered, whichever way they counted", () => {
  expect(traceByRule(trace).map((total) => total.rule)).toEqual([
    "key.change",
    "chord.fit",
    "chord.idle",
  ]);
});

test("a rule that summed to nothing has no effect", () => {
  expect(traceByRule(trace).filter(hasEffect).length).toBe(2);
});
