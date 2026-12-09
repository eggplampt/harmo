import { listWords } from "./grammar";
import { chordSection } from "./explanationChord";
import { type Hindsight, hindsightSections } from "./explanationHindsight";
import { figureWords, readingName } from "./explanationNotes";
import { keySection } from "./explanationKey";
import { bassSection, changeSection, whichChordSection } from "./explanationOtherChord";
import { type Question, offerQuestions } from "./explanationQuestions";
import { seventhSection } from "./explanationSeventh";
import type {
  ExplanationInput,
  ExplanationSection,
  ReadingTable,
  Source,
} from "./explanationTypes";

/**
 * Explains the readings offered for a chord as a teacher would: what sounds and which notes form the chord,
 * then each question on which the readings disagree, with the evidence on each side and what would settle it,
 * then the readings as the answers to those questions. With hindsight, it adds how later music answers them.
 * Every sentence is written from findings that the document records for these readings.
 */
export function explanation(input: ExplanationInput, hindsight?: Hindsight): ExplanationSection[] {
  const questions = offerQuestions(input.offers, input.inspected);
  const asked = questions.flatMap((question) => {
    const section = questionSection(input, question);
    return section && section.sentences.length > 0 ? [section] : [];
  });
  const summary = summarySection(input, questions, asked);
  const later = hindsight ? hindsightSections(input, questions, hindsight) : [];
  return [chordSection(input), ...asked, summary, ...later].filter(
    (section): section is ExplanationSection => section !== null,
  );
}

function questionSection(input: ExplanationInput, question: Question): ExplanationSection | null {
  if (question.kind === "seventh") return seventhSection(input, question);
  if (question.kind === "key") return keySection(input, question);
  if (question.kind === "chord") return whichChordSection(input, question);
  if (question.kind === "change") return changeSection(input, question);
  return bassSection(input, question);
}

/** Gathers the readings as the answers to the questions: a table for two questions of two answers each. */
function summarySection(
  input: ExplanationInput,
  questions: Question[],
  asked: ExplanationSection[],
): ExplanationSection | null {
  if (asked.length < 2) return null;
  const sources: Source[] = asked.flatMap(
    (section) => section.sentences[0]?.sources.slice(0, 1) ?? [],
  );
  const name = (offer: number) => readingName(input.offers[offer]!.reading);
  const counted = questions.length === 2 && questions.every((q) => q.answers.length === 2);
  const text = counted
    ? `The two questions give ${countName(input.offers.length)} readings, one for each pair of answers: ${listWords(input.offers.map((_, offer) => name(offer)))}.`
    : `The ${countName(asked.length)} questions give ${countName(input.offers.length)} readings: ${listWords(input.offers.map((_, offer) => name(offer)))}.`;
  const table = counted ? readingTable(input, questions as [Question, Question]) : undefined;
  return { title: "The readings", sentences: [{ text, sources, notes: [] }], table };
}

function countName(count: number): string {
  return ["no", "one", "two", "three", "four", "five", "six"][count] ?? String(count);
}

/** Lays out the readings with a row for each answer to the second question and a column for each answer to the first. */
function readingTable(
  input: ExplanationInput,
  [columns, rows]: [Question, Question],
): ReadingTable {
  const label = (question: Question, value: string) =>
    question.kind === "key"
      ? `in ${value}`
      : question.kind === "seventh"
        ? value === "seventh"
          ? "with the seventh"
          : "triad"
        : value;
  return {
    columns: columns.answers.map((answer) => label(columns, answer.value)),
    rows: rows.answers.map((row) => ({
      answer: label(rows, row.value),
      cells: columns.answers.map((column) => {
        const offer = row.offers.find((index) => column.offers.includes(index));
        return offer === undefined ? "" : figureWords(input.offers[offer]!.reading.figure);
      }),
    })),
  };
}
