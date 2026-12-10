import type { Reading } from "../analysisDocument";
import { INVERSIONS, bassOf, chordPhrase, chordSymbol, isBassOf } from "./chordSymbol";
import { capitalized, listWords } from "./grammar";
import { conditionWords, noteFigure, oneFindingEachNote } from "./explanationFigures";
import { functionName } from "./explanationKey";
import {
  atWords,
  distinctNotes,
  noteWords,
  onsetsWords,
  pitchName,
  readingName,
} from "./explanationNotes";
import type { Question } from "./explanationQuestions";
import { hasSeventh } from "./explanationQuestions";
import {
  type ExplanationInput,
  type ExplanationSection,
  type Located,
  type Sentence,
  because,
  findingsOf,
  sentence,
} from "./explanationTypes";

const MEMBERS = ["root", "third", "fifth", "seventh"];

/** Names a chord by its function as a teacher heads a question with it: "tonic six-four", "dominant seventh". */
export function functionHeading(reading: Reading): string {
  const name = functionName(reading.figure) ?? `${noteWords(reading.root ?? reading.chord)} chord`;
  const seventh = hasSeventh(reading) ? " seventh" : "";
  const sixFour = !hasSeventh(reading) && reading.inversion === 2 ? " six-four" : "";
  const [own, target] = name.split(" of the ");
  const kind = `${seventh}${sixFour}`;
  const qualified = own!.endsWith(" chord")
    ? `${own!.slice(0, -" chord".length)}${kind} chord`
    : `${own}${kind}`;
  return target ? `${qualified} of the ${target}` : qualified;
}

/** Writes the section on which chord the notes form, as each of two readings with different roots hears them. */
export function whichChordSection(input: ExplanationInput, question: Question): ExplanationSection {
  const [a, b] = question.pair.map((offer) => input.offers[offer]!.reading) as [Reading, Reading];
  const [headA, headB] = [functionHeading(a), functionHeading(b)];
  const title =
    headA === headB
      ? `${chordSymbol(a)} or ${chordSymbol(b)}?`
      : `${capitalized(headA)} or ${headB}?`;
  return {
    title,
    sentences: foldAfter(question.pair.flatMap((offer) => hearingSentences(input, offer))),
  };
}

/** How many reasons a question's section gives in its text; the rest are folded behind "more reasons". */
export const REASONS_SHOWN = 2;

/** Folds the reasons of a section after the first few, keeping the sentences that are not reasons in the text. */
export function foldAfter(sentences: Sentence[], shown = REASONS_SHOWN): Sentence[] {
  let reasons = 0;
  return sentences.map((item) => {
    if (!item.argument) return item;
    reasons += 1;
    return reasons > shown ? { ...item, more: true } : item;
  });
}

/** Says how one reading hears the notes: the chord they form over its bass, then the notes it hears outside the chord, alike figures together. */
function hearingSentences(input: ExplanationInput, offer: number): Sentence[] {
  const reading = input.offers[offer]!.reading;
  const sounding = findingsOf(input, offer, "chord.compatibility", "slice_notes");
  const notes = distinctNotes(sounding.flatMap((l) => l.finding.found_notes ?? []));
  const bass = findingsOf(input, offer, "chord.bass_note", "bass");
  const bassNote = bass[0]?.finding.found_notes?.[0];
  const over = bassNote ? `, with ${noteWords(pitchName(bassNote.name))} in the bass` : "";
  const outside = findingsOf(input, offer, "chord.ornamental_dissonance", "nonchord_tone");
  const every = outside.length === 0 ? ", and every note belongs to it" : "";
  const first = because(
    input,
    sentence(
      `Heard as ${readingName(reading)}, the notes form ${chordPhrase(reading)}${over}${every}.`,
      [...sounding.slice(0, 1), ...bass],
      notes.filter((n) => n.role !== "nonchord" && MEMBERS.includes(n.role)),
    ),
    "chord.compatibility",
    "slice_notes",
  );
  const groups = new Map<string, Located[]>();
  for (const located of oneFindingEachNote(outside)) {
    if (!located.finding.found_notes?.some((n) => n.role === "nonchord")) continue;
    const figure = noteFigure(located.finding);
    const motion = noteFigure(located.finding, false, "").words;
    const key = `${motion} ${figure.argument.concessions.map((c) => c.name)}`;
    groups.set(key, [...(groups.get(key) ?? []), located]);
  }
  const each = [...groups.values()].map((group) => {
    const found = group.flatMap((l) => l.finding.found_notes ?? []);
    const moving = distinctNotes(found.filter((n) => n.role === "nonchord"));
    const pitchNames = [...new Set(moving.map((n) => noteWords(pitchName(n.name))))];
    const plural = pitchNames.length > 1;
    const manyTimes = new Set(moving.map((n) => n.onset)).size > 1;
    const targets = group.map((l) => {
      const to = l.finding.found_notes?.find((n) => n.role === "step_to" || n.role === "moves_to");
      return to ? noteWords(pitchName(to.name)) : "";
    });
    const figure = noteFigure(
      group[0]!.finding,
      plural,
      listWords([...new Set(targets.filter(Boolean))]),
    );
    const pronoun = plural ? "they" : "it";
    const concessions = figure.argument.concessions.flatMap((c) => conditionWords(c.name) ?? []);
    const fall = plural
      ? concessions.map((words) => words.replace(/^falls/, "fall").replace(/^is /, "are "))
      : concessions;
    const although = fall.length > 0 ? `, although ${pronoun} ${listWords(fall)}` : "";
    const moves = plural || !manyTimes ? pronoun : "each time it";
    const made = sentence(
      `The ${listWords(pitchNames)} ${atWords(
        input,
        moving.map((n) => n.onset),
      )} ${plural ? "are" : "is"} outside the chord: ${moves} ${figure.words}${although}.`,
      group,
      found,
    );
    return {
      ...because(input, made, "chord.ornamental_dissonance", figure.about),
      argument: figure.argument,
    };
  });
  return [first, ...each];
}

/** Writes the section on which note is the bass, as each of two readings of the same chord decides it. */
export function bassSection(input: ExplanationInput, question: Question): ExplanationSection {
  const sentences = question.pair.map((offer) => {
    const reading = input.offers[offer]!.reading;
    const bass = findingsOf(input, offer, "chord.bass_note", "bass");
    const note = bass[0]?.finding.found_notes?.[0];
    const words = !note
      ? "the bass is not recorded"
      : isBassOf(reading, note.name)
        ? `the bass is ${noteWords(note.name)}, on ${onsetsWords(input, [note.onset])}`
        : `the bass is ${noteWords(bassOf(reading)!)}, the chord member sounding lowest at the beat`;
    return because(
      input,
      sentence(`Heard as ${readingName(reading)}, ${words}.`, bass, note ? [note] : []),
      "chord.bass_note",
      "bass",
    );
  });
  const [a, b] = question.pair.map((offer) => input.offers[offer]!.reading);
  return { title: `${capitalized(positionName(a!))} or ${positionName(b!)}?`, sentences };
}

function positionName(reading: Reading): string {
  return INVERSIONS[reading.inversion] ?? "inversion";
}

/** Writes the section on where the chord changes: a new chord here, or the chord before going on. */
export function changeSection(input: ExplanationInput, question: Question): ExplanationSection {
  const moment = Math.max(...question.pair.map((offer) => input.offers[offer]!.span?.[0] ?? 0));
  const here = onsetsWords(input, [moment], true);
  const sentences = question.pair.map((offer) => {
    const { reading, span } = input.offers[offer]!;
    const bass = findingsOf(input, offer, "chord.bass_note", "bass");
    const note = bass[0]?.finding.found_notes?.[0];
    const bassName = note ? noteWords(pitchName(note.name)) : "";
    const start = span?.[0] ?? moment;
    const text =
      start < moment - 1e-6
        ? `Heard as ${readingName(reading)}, the chord that began at ${onsetsWords(input, [start], true)}${bassName ? `, with ${bassName} in the bass,` : ""} goes on through ${here}.`
        : `Heard as ${readingName(reading)}, a new chord begins at ${here}${bassName ? `, with ${bassName} in the bass` : ""}.`;
    return because(input, sentence(text, bass, note ? [note] : []), "chord.bass_note", "bass");
  });
  return { title: `Does the chord change at ${here}?`, sentences };
}
