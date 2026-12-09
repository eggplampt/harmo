import type { AnalysisDocument, Segment } from "../analysisDocument";
import { listWords } from "./grammar";
import { cadenceInKeyWords } from "./readingWords";
import type { Question } from "./explanationQuestions";
import type { ExplanationInput, ExplanationSection, Sentence } from "./explanationTypes";

/** What the whole-piece view adds: the document and the span of the reading ranked first at the end. */
export interface Hindsight {
  document: AnalysisDocument;
  segment: Segment;
  place(time: number, measure: string): string;
}

const QUESTION_NAMES: Record<string, string> = {
  chord: "which chord this is",
  seventh: "whether the chord has a seventh",
  bass: "which note is the bass",
};

/** Writes how later music answers the questions, from the key changes, cadences and rank histories of the document. */
export function hindsightSection(
  input: ExplanationInput,
  questions: Question[],
  hindsight: Hindsight,
): ExplanationSection | null {
  const keyFirst = [...questions].sort(
    (a, b) => Number(b.kind === "key") - Number(a.kind === "key"),
  );
  const sentences = keyFirst.flatMap((question) =>
    question.kind === "key" ? keySentences(question, hindsight) : otherSentence(input, question),
  );
  return sentences.length > 0 ? { title: "How the music answers", sentences } : null;
}

/** Says where the listener comes to hear the passage in a key, by which pivot, and which cadence confirms it. */
function keySentences(question: Question, { document, segment, place }: Hindsight): Sentence[] {
  const keys = question.answers.map((answer) => answer.value);
  const changes = document.key_changes?.top ?? [];
  const index = changes.findLastIndex((change) => change.time <= segment.start + 1e-6);
  const change = changes[index];
  if (!change || !keys.includes(change.to) || change.to !== segment.reading.key) return [];
  const heard = change.heard
    ? `from ${place(change.heard.time, change.heard.measure)}`
    : "in the end";
  const pivot = change.pivot
    ? `, with the ${change.pivot.chord.replace(/M$/, "")} chord at ${place(change.pivot.time, change.pivot.measure)} as the pivot (${change.pivot.from_figure} in ${change.from}, ${change.pivot.to_figure} in ${change.to})`
    : "";
  const sentences: Sentence[] = [
    {
      text: `The music answers the key question in ${change.to}: ${heard}, the listener hears the passage in ${change.to}${pivot}.`,
      sources: [{ kind: "keyChange", index }],
      notes: [],
    },
  ];
  const cadences = document.cadences.top;
  const confirming = cadences.findIndex(
    (cadence) =>
      cadence.key === change.to &&
      cadence.time > segment.start &&
      ["PAC", "IAC"].includes(cadence.kind),
  );
  const cadence = cadences[confirming];
  if (cadence)
    sentences.push({
      text: `${capitalizedArticle(cadenceInKeyWords(cadence))} at ${place(cadence.time, cadence.measure)} confirms it.`,
      sources: [{ kind: "cadence", index: confirming }],
      notes: [],
    });
  return sentences;
}

function capitalizedArticle(words: string): string {
  return words.charAt(0).toUpperCase() + words.slice(1);
}

/** Says whether the reading that answers a question otherwise is kept to the end or given up, and where. */
function otherSentence(input: ExplanationInput, question: Question): Sentence[] {
  const name = QUESTION_NAMES[question.kind];
  if (!name) return [];
  const [a, b] = question.pair;
  const steps = [a, b].map((offer) => input.offers[offer]!.rank_history);
  const left = [a, b].flatMap((offer, side) => {
    const leaving = steps[side]!.find((step) => step.left_beam)?.left_beam;
    return leaving ? [{ offer, leaving }] : [];
  });
  if (left.length === 0)
    return [
      {
        text: `The music never settles ${name}: both readings stay possible to the end.`,
        sources: [a, b].map((offer) => ({ kind: "rank" as const, offer })),
        notes: [],
      },
    ];
  const words = left.map(
    ({ offer, leaving }) =>
      `${input.offers[offer]!.reading.figure} in ${input.offers[offer]!.reading.key} at m. ${leaving.measure}`,
  );
  return [
    {
      text: `The question of ${name} stays open until the listener stops hearing ${listWords(words)}.`,
      sources: left.map(({ offer }) => ({ kind: "rank" as const, offer })),
      notes: [],
    },
  ];
}
