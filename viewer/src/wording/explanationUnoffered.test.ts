import { expect, test } from "vitest";
import type { RevisionRule } from "../analysisDocument";
import { offer, reading } from "../testing/documentBuilders";
import type { ExplanationInput } from "./explanationTypes";
import { type Unoffered, type UnofferedContext, unofferedSection } from "./explanationUnoffered";

const FIRST = reading("C", "I", { root: "C" });
const HELD = offer("a", "III", 2.4, { reading: reading("a", "III", { root: "C" }) });

function inputOf(): ExplanationInput {
  return {
    offers: [offer("C", "I", 0, { reading: FIRST }), HELD],
    inspected: 1,
    beatOf: (time) => ({ measure: String(Math.floor(time / 4) + 1), beat: 1 + (time % 4) }),
    measureOf: (slice) => String(Math.floor(slice / 4) + 1),
  };
}

const CONTEXT: UnofferedContext = {
  name: "III in a",
  margin: 1.75,
  count: 4,
  place: (time, measure) => `m. ${measure}, beat ${1 + (time % 4)}`,
  summary: (rule) =>
    rule === "chord.strong_beat" ? "Prefer chord changes on strong beats. More." : undefined,
};

function share(rule: string, amount: number): RevisionRule {
  return { rule, amount, to: [], from: [] };
}

function held(rules: RevisionRule[], extra: Partial<Unoffered> = {}): Unoffered {
  return {
    status: "held",
    left_out_by: "margin",
    offer: HELD,
    first: FIRST,
    rank: 3,
    gap: 2.4,
    rules,
    ...extra,
  };
}

function texts(unoffered: Unoffered): string[] {
  return unofferedSection(inputOf(), unoffered, CONTEXT).sentences.map((s) => s.text);
}

test("a held reading says where it stands and that it lies beyond the margin", () => {
  expect(texts(held([]))[0]).toBe(
    "Heard as III in a, the chord stands third among the readings held, 2.40 below I in C. Only readings within 1.75 of the first are offered.",
  );
});

test("a dropped reading says where the search let it go and why", () => {
  const dropped = { time: 8, measure: "3", cause: "beam_width", score_gap: 3.1 };
  expect(texts(held([], { status: "dropped", dropped }))[0]).toContain(
    "until m. 3, beat 1, where it fell 3.10 below the best interpretation and was dropped: the search keeps only so many interpretations",
  );
});

test("a reading the search never held says so", () => {
  expect(texts({ status: "never_held", rules: [] })[0]).toContain(
    "the search never kept such a reading here",
  );
});

test("a rule without worded findings is given by its summary's first sentence", () => {
  expect(texts(held([share("chord.strong_beat", 0.5)]))[1]).toBe(
    "The rule “Prefer chord changes on strong beats” favours I in C (by 0.50).",
  );
});

test("the rules on the reading's own side are given once, after those against it", () => {
  expect(texts(held([share("chord.strong_beat", -0.25)]))[1]).toBe(
    "On its side, the rule “Prefer chord changes on strong beats” favours III in a (by 0.25).",
  );
});

test("reasons beyond the first two are folded", () => {
  const rules = ["a", "b", "c"].map((name) => share(`x.${name}`, 1));
  const section = unofferedSection(inputOf(), held(rules), CONTEXT);
  expect(section.sentences.filter((s) => s.more).length).toBe(1);
});
