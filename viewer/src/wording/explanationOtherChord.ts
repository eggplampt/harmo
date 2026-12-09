import type { FoundNote } from "../analysisDocument";
import { chordSymbol } from "./chordSymbol";
import { listWords } from "./grammar";
import { distinctNotes, noteWords, onsetsWords, pitchName } from "./explanationNotes";
import type { Question } from "./explanationQuestions";
import { motionWords } from "./explanationSeventh";
import {
  type ExplanationInput,
  type ExplanationSection,
  type Sentence,
  findingsOf,
  sentence,
} from "./explanationTypes";

const MEMBERS = ["root", "third", "fifth", "seventh"];

/** Writes the section on which chord the notes form, as each of two readings with different roots hears them. */
export function whichChordSection(input: ExplanationInput, question: Question): ExplanationSection {
  return {
    title: `${question.pair.map((offer) => chordSymbol(input.offers[offer]!.reading)).join(" or ")}?`,
    sentences: question.pair.map((offer) => hearingSentence(input, offer)),
  };
}

/** Says how one reading hears the notes: its chord tones over its bass, and the notes it hears outside the chord. */
function hearingSentence(input: ExplanationInput, offer: number): Sentence {
  const reading = input.offers[offer]!.reading;
  const sounding = findingsOf(input, offer, "chord.compatibility", "slice_notes");
  const notes = distinctNotes(sounding.flatMap((l) => l.finding.found_notes ?? []));
  const bass = findingsOf(input, offer, "chord.bass_note", "bass");
  const bassNote = bass[0]?.finding.found_notes?.[0];
  const members = MEMBERS.flatMap((member) => {
    const note = notes.find((n) => n.role === member);
    return note ? [noteWords(pitchName(note.name))] : [];
  });
  const over = bassNote ? ` over ${noteWords(pitchName(bassNote.name))} in the bass` : "";
  const first = `Heard as ${reading.figure} in ${reading.key}, the chord tones are ${listWords(members)}${over}`;
  const outside = findingsOf(input, offer, "chord.ornamental_dissonance", "nonchord_tone");
  if (outside.length === 0)
    return sentence(
      `${first}, and every note belongs to the chord.`,
      [...sounding, ...bass],
      notes,
    );
  const nonchord: FoundNote[] = outside.flatMap((l) =>
    (l.finding.found_notes ?? []).filter((n) => n.role === "nonchord"),
  );
  const distinct = distinctNotes(nonchord);
  const names = listWords([...new Set(distinct.map((n) => noteWords(pitchName(n.name))))]);
  const where = onsetsWords(
    input,
    distinct.map((n) => n.onset),
  );
  const motion = motionWords(outside, distinct.length > 1);
  const verb = distinct.length > 1 ? "are" : "is";
  const pronoun = distinct.length > 1 ? "they" : "it";
  return sentence(
    `${first}; the ${names} on ${where} ${verb} outside the chord: ${pronoun} ${motion}.`,
    [...sounding, ...bass, ...outside],
    [...notes, ...nonchord],
  );
}

/** Writes the section on which note is the bass, as each of two readings of the same chord decides it. */
export function bassSection(input: ExplanationInput, question: Question): ExplanationSection {
  const sentences = question.pair.map((offer) => {
    const reading = input.offers[offer]!.reading;
    const bass = findingsOf(input, offer, "chord.bass_note", "bass");
    const note = bass[0]?.finding.found_notes?.[0];
    const words = note
      ? `the bass is ${noteWords(note.name)}, on ${onsetsWords(input, [note.onset])}, the lowest chord tone where the chord is heard`
      : "the bass is not recorded";
    return sentence(`Heard as ${reading.figure}, ${words}.`, bass, note ? [note] : []);
  });
  return { title: "Which note is the bass?", sentences };
}
