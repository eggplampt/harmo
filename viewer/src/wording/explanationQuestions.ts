import type { JointOffer, Reading } from "../analysisDocument";
import { INVERSIONS } from "./chordSymbol";
import { noteWords, onsetsWords } from "./explanationNotes";
import type { ExplanationInput } from "./explanationTypes";

/**
 * What the offered readings of a chord can disagree on: which chord it is, whether it has a seventh,
 * which of its notes is the bass, and which key it is in.
 */
export type QuestionKind = "chord" | "change" | "seventh" | "bass" | "key";

/** A question on which the offered readings disagree, with the offers that give each answer. */
export interface Question {
  kind: QuestionKind;
  answers: { value: string; offers: number[] }[];
  /** Two offers that answer the question differently and agree as far as possible on the others. */
  pair: [number, number];
}

const ORDER: QuestionKind[] = ["chord", "change", "seventh", "bass", "key"];

/** The answer a reading gives to each question. */
function answerOf(reading: Reading, kind: QuestionKind, span?: [number, number]): string {
  if (kind === "change") return String(span?.[0] ?? "");
  if (kind === "key") return reading.key;
  if (kind === "chord") return reading.root ?? reading.chord;
  if (kind === "seventh") return hasSeventh(reading) ? "seventh" : "triad";
  return String(reading.inversion);
}

/** Words for an answer to a question, as a heading of the readings' table: "first inversion", "in D". */
export function answerWords(input: ExplanationInput, kind: QuestionKind, value: string): string {
  if (kind === "key") return `in ${value}`;
  if (kind === "seventh") return value === "seventh" ? "with the seventh" : "triad";
  if (kind === "bass") return INVERSIONS[Number(value)] ?? value;
  if (kind === "chord") return /^[A-G][#b]*$/.test(value) ? `${noteWords(value)} chord` : value;
  const place = onsetsWords(input, [Number(value)], true);
  return place ? `from ${place}` : value;
}

export function hasSeventh(reading: Reading): boolean {
  return (reading.quality ?? reading.chord).includes("7");
}

/** The questions on which two readings must agree to make a fair pair for a question, best first. */
const PAIRED_ON: Record<QuestionKind, QuestionKind[][]> = {
  chord: [["key"], []],
  change: [["key", "chord"], ["chord"]],
  seventh: [["key", "chord"]],
  bass: [["key", "chord", "seventh"]],
  key: [["chord", "seventh", "bass"], ["chord"]],
};

/** Returns the questions on which the offered readings disagree, in the order an explanation takes them. */
export function offerQuestions(offers: JointOffer[], inspected: number): Question[] {
  const asked = ORDER.flatMap((kind) => {
    const pair = pairFor(offers, kind, inspected);
    if (!pair) return [];
    const values = [...new Set(offers.map((offer) => answerOf(offer.reading, kind, offer.span)))];
    const answers = values.map((value) => ({
      value,
      offers: offers.flatMap((offer, index) =>
        answerOf(offer.reading, kind, offer.span) === value ? [index] : [],
      ),
    }));
    return [{ kind, answers, pair } as Question];
  });
  const change = asked.find((q) => q.kind === "change");
  const sameAsChange = (q: Question) =>
    q.kind === "bass" && change !== undefined && q.pair.every((o) => change.pair.includes(o));
  return asked.filter((q) => !sameAsChange(q));
}

/** Finds two offers that answer a question differently and agree on the questions it is paired on. */
function pairFor(
  offers: JointOffer[],
  kind: QuestionKind,
  inspected: number,
): [number, number] | undefined {
  const indices = offers.map((_, index) => index);
  const byPreference = [inspected, ...indices.filter((index) => index !== inspected)];
  for (const agreeing of PAIRED_ON[kind]) {
    for (const first of byPreference) {
      const a = offers[first]?.reading;
      if (!a) continue;
      const spanA = offers[first]!.span;
      const second = indices.find((index) => {
        const b = offers[index]!.reading;
        const spanB = offers[index]!.span;
        return (
          answerOf(a, kind, spanA) !== answerOf(b, kind, spanB) &&
          agreeing.every((other) => answerOf(a, other) === answerOf(b, other))
        );
      });
      if (second !== undefined) return [first, second];
    }
  }
  return undefined;
}
