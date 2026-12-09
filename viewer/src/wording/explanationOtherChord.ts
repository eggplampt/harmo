import type { FoundNote, Reading } from "../analysisDocument";
import { chordPhrase, chordSymbol } from "./chordSymbol";
import { capitalized, listWords } from "./grammar";
import { conditionWords, noteFigure } from "./explanationFigures";
import { functionName } from "./explanationKey";
import { distinctNotes, noteWords, onsetsWords, pitchName, readingName } from "./explanationNotes";
import type { Question } from "./explanationQuestions";
import { hasSeventh } from "./explanationQuestions";
import {
  type ExplanationInput,
  type ExplanationSection,
  type Sentence,
  because,
  findingsOf,
  sentence,
} from "./explanationTypes";

const MEMBERS = ["root", "third", "fifth", "seventh"];

/** Names a chord by its function as a teacher heads a question with it: "tonic six-four", "dominant seventh". */
function functionHeading(reading: Reading): string {
  const name = functionName(reading.figure) ?? `${noteWords(reading.root ?? reading.chord)} chord`;
  const seventh = hasSeventh(reading) ? " seventh" : "";
  const sixFour = !hasSeventh(reading) && reading.inversion === 2 ? " six-four" : "";
  return `${name}${seventh}${sixFour}`;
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
    sentences: question.pair.flatMap((offer) => hearingSentences(input, offer)),
  };
}

/** Says how one reading hears the notes: its chord tones over its bass, then each note it hears outside the chord. */
function hearingSentences(input: ExplanationInput, offer: number): Sentence[] {
  const reading = input.offers[offer]!.reading;
  const sounding = findingsOf(input, offer, "chord.compatibility", "slice_notes");
  const notes = distinctNotes(sounding.flatMap((l) => l.finding.found_notes ?? []));
  const bass = findingsOf(input, offer, "chord.bass_note", "bass");
  const bassNote = bass[0]?.finding.found_notes?.[0];
  const members = MEMBERS.flatMap((member) => {
    const note = notes.find((n) => n.role === member);
    return note ? [noteWords(pitchName(note.name))] : [];
  });
  const over = bassNote ? `, with ${noteWords(pitchName(bassNote.name))} in the bass` : "";
  const outside = findingsOf(input, offer, "chord.ornamental_dissonance", "nonchord_tone");
  const every = outside.length === 0 ? ", and every note belongs to the chord" : "";
  const first = because(
    input,
    sentence(
      `Heard as ${readingName(reading)}, ${listWords(members)} form ${chordPhrase(reading)}${over}${every}.`,
      [...sounding.slice(0, 1), ...bass],
      notes.filter((n) => n.role !== "nonchord"),
    ),
    "chord.compatibility",
    "slice_notes",
  );
  const each = outside.flatMap((located) => {
    const note = located.finding.found_notes?.find((n) => n.role === "nonchord");
    if (!note) return [];
    const figure = noteFigure(located.finding);
    const concessions = figure.argument.concessions.flatMap((c) => conditionWords(c.name) ?? []);
    const although = concessions.length > 0 ? `, although it ${listWords(concessions)}` : "";
    const named: FoundNote[] = located.finding.found_notes ?? [];
    const made = sentence(
      `The ${noteWords(pitchName(note.name))} on ${onsetsWords(input, [note.onset])} is outside the chord: it ${figure.words}${although}.`,
      [located],
      named,
    );
    return [
      {
        ...because(input, made, "chord.ornamental_dissonance", figure.about),
        argument: figure.argument,
      },
    ];
  });
  return [first, ...each];
}

/** Writes the section on which note is the bass, as each of two readings of the same chord decides it. */
export function bassSection(input: ExplanationInput, question: Question): ExplanationSection {
  const sentences = question.pair.map((offer) => {
    const reading = input.offers[offer]!.reading;
    const bass = findingsOf(input, offer, "chord.bass_note", "bass");
    const note = bass[0]?.finding.found_notes?.[0];
    const words = note
      ? `the bass is ${noteWords(note.name)}, on ${onsetsWords(input, [note.onset])}`
      : "the bass is not recorded";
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
  return ["root position", "first inversion", "second inversion", "third inversion"][
    reading.inversion
  ]!;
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
