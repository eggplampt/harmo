import type { FoundNote, JointOffer, Reading, RuleFinding } from "../analysisDocument";

/**
 * Where a sentence of an explanation comes from: a rule's finding in one offered reading,
 * or a record of the document that holds what later music did.
 */
export type Source =
  | { kind: "finding"; offer: number; finding: number }
  | { kind: "keyChange"; index: number }
  | { kind: "cadence"; index: number }
  | { kind: "rank"; offer: number };

/** A sentence of an explanation with the sources it is written from and the notes it names. */
export interface Sentence {
  /** A few words set before the sentence, such as "Toward G:", that group it with others. */
  lead?: string;
  text: string;
  sources: Source[];
  notes: FoundNote[];
}

/** The readings as the answers to two questions: a row for each answer to one, a column for each answer to the other. */
export interface ReadingTable {
  columns: string[];
  rows: { answer: string; cells: string[] }[];
}

export interface ExplanationSection {
  title: string;
  sentences: Sentence[];
  table?: ReadingTable;
}

/** What an explanation is written from: the readings offered for one chord, and how to name places in the score. */
export interface ExplanationInput {
  offers: JointOffer[];
  /** The index of the offer being inspected. */
  inspected: number;
  /** Gives the measure number and beat of a time. */
  beatOf(time: number): { measure: string; beat: number } | undefined;
  /** Gives the measure number of a slice. */
  measureOf(slice: number): string | undefined;
}

/** A finding together with where it sits in the input, so that a sentence can cite it. */
export interface Located {
  finding: RuleFinding;
  source: Source;
  reading: Reading;
}

/** Returns an offer's findings by a rule, and by kind if given, with their sources. */
export function findingsOf(
  input: ExplanationInput,
  offer: number,
  rule: string,
  kind?: string,
): Located[] {
  const found = input.offers[offer]?.findings ?? [];
  const reading = input.offers[offer]!.reading;
  return found.flatMap((finding, index) =>
    finding.rule === rule && (kind === undefined || finding.kind === kind)
      ? [{ finding, source: { kind: "finding" as const, offer, finding: index }, reading }]
      : [],
  );
}

/** Builds a sentence from its text and the findings it is written from. */
export function sentence(text: string, from: Located[], notes: FoundNote[] = []): Sentence {
  return { text, sources: from.map((located) => located.source), notes };
}
