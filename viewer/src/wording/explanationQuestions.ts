import type { JointOffer, Reading } from "../analysisDocument";

/**
 * What the offered readings of a chord can disagree on: which chord it is, whether it has a seventh,
 * which of its notes is the bass, and which key it is in.
 */
export type QuestionKind = "chord" | "seventh" | "bass" | "key";

/** A question on which the offered readings disagree, with the offers that give each answer. */
export interface Question {
  kind: QuestionKind;
  answers: { value: string; offers: number[] }[];
  /** Two offers that answer the question differently and agree as far as possible on the others. */
  pair: [number, number];
}

const ORDER: QuestionKind[] = ["chord", "seventh", "bass", "key"];

/** The answer a reading gives to each question. */
function answerOf(reading: Reading, kind: QuestionKind): string {
  if (kind === "key") return reading.key;
  if (kind === "chord") return reading.root ?? reading.chord;
  if (kind === "seventh") return hasSeventh(reading) ? "seventh" : "triad";
  return String(reading.inversion);
}

export function hasSeventh(reading: Reading): boolean {
  return (reading.quality ?? reading.chord).includes("7");
}

/** The questions on which two readings must agree to make a fair pair for a question, best first. */
const PAIRED_ON: Record<QuestionKind, QuestionKind[][]> = {
  chord: [["key"], []],
  seventh: [["key", "chord"]],
  bass: [["key", "chord", "seventh"]],
  key: [["chord", "seventh", "bass"], ["chord"]],
};

/** Returns the questions on which the offered readings disagree, in the order an explanation takes them. */
export function offerQuestions(offers: JointOffer[], inspected: number): Question[] {
  return ORDER.flatMap((kind) => {
    const pair = pairFor(offers, kind, inspected);
    if (!pair) return [];
    const values = [...new Set(offers.map((offer) => answerOf(offer.reading, kind)))];
    const answers = values.map((value) => ({
      value,
      offers: offers.flatMap((offer, index) =>
        answerOf(offer.reading, kind) === value ? [index] : [],
      ),
    }));
    return [{ kind, answers, pair }];
  });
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
      const second = indices.find((index) => {
        const b = offers[index]!.reading;
        return (
          answerOf(a, kind) !== answerOf(b, kind) &&
          agreeing.every((other) => answerOf(a, other) === answerOf(b, other))
        );
      });
      if (second !== undefined) return [first, second];
    }
  }
  return undefined;
}
