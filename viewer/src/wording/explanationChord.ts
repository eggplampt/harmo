import type { FoundNote } from "../analysisDocument";
import { chordWords } from "./chordSymbol";
import { capitalized, listWords } from "./grammar";
import { distinctNotes, noteWords, onsetsWords, pitchName } from "./explanationNotes";
import {
  type ExplanationInput,
  type ExplanationSection,
  type Located,
  type Sentence,
  findingsOf,
  sentence,
} from "./explanationTypes";

const MEMBERS = ["root", "third", "fifth", "seventh"];

/** Writes the section on what sounds and which notes form the chord, as the inspected reading hears it. */
export function chordSection(input: ExplanationInput): ExplanationSection | null {
  const offer = input.inspected;
  const sounding = findingsOf(input, offer, "chord.compatibility", "slice_notes");
  if (sounding.length === 0) return null;
  const notes = distinctNotes(sounding.flatMap((located) => located.finding.found_notes ?? []));
  const widest = widestOffer(input);
  const heard = findingsOf(input, widest, "chord.compatibility", "slice_notes");
  const heardNotes = distinctNotes(heard.flatMap((located) => located.finding.found_notes ?? []));
  const sentences = [
    ...soundingSentences(input, heard, heardNotes),
    membersSentence(input, sounding, notes),
    nonchordSentence(input, sounding, notes),
  ].filter((item): item is Sentence => item !== null);
  return { title: "The chord", sentences };
}

/** Returns the offer whose segment reaches furthest, which has heard the most of the chord's music. */
function widestOffer(input: ExplanationInput): number {
  const end = (offer: number) => input.offers[offer]?.span?.[1] ?? 0;
  return input.offers.reduce(
    (best, _, offer) => (end(offer) > end(best) ? offer : best),
    input.inspected,
  );
}

/** Says what the melody holds and what sounds below it, beat by beat. */
function soundingSentences(
  input: ExplanationInput,
  from: Located[],
  notes: FoundNote[],
): Sentence[] {
  const start = input.offers[input.inspected]?.span?.[0] ?? notes[0]?.onset ?? 0;
  const melody = notes.filter((note) => note.melody);
  const below = notes.filter((note) => !note.melody);
  const held = melody
    .filter((note) => note.onset < start - 1e-6)
    .map((note) => noteWords(note.name));
  const struck = melody
    .filter((note) => note.onset >= start - 1e-6)
    .map((note) => `${noteWords(note.name)} on ${onsetsWords(input, [note.onset])}`);
  const melodyWords = [
    held.length > 0 ? `holds ${listWords(held)}` : "",
    struck.length > 0 ? `has ${listWords(struck)}` : "",
  ].filter(Boolean);
  const sentences: Sentence[] = [];
  if (melody.length > 0)
    sentences.push(sentence(`The melody ${melodyWords.join(", then ")}.`, from, melody));
  const beats = groupByBeat(input, below, start);
  if (beats.length > 0) {
    const lead = melody.length > 0 ? "Below it" : "The music sounds";
    sentences.push(sentence(`${lead}: ${beats.join("; ")}.`, from, below));
  }
  return sentences;
}

/** Writes the lower notes beat by beat: "A3–D4–B3–D4 on beat 2". Notes struck together are joined by spaces. */
function groupByBeat(input: ExplanationInput, notes: FoundNote[], start: number): string[] {
  const groups = new Map<string, Map<number, FoundNote[]>>();
  for (const note of notes) {
    const onset = Math.max(note.onset, start);
    const place = input.beatOf(onset);
    const beatKey = place ? `${place.measure}:${Math.floor(place.beat)}` : "";
    const group = groups.get(beatKey) ?? new Map<number, FoundNote[]>();
    group.set(note.onset, [...(group.get(note.onset) ?? []), note]);
    groups.set(beatKey, group);
  }
  return [...groups.entries()].map(([beatKey, byOnset]) => {
    const line = [...byOnset.values()].map((struck) =>
      struck.map((n) => noteWords(n.name)).join(" "),
    );
    const beat = beatKey.split(":")[1];
    return `${line.join("–")} on beat ${beat}`;
  });
}

/** Names the chord members that sound and the chord they form. */
function membersSentence(
  input: ExplanationInput,
  from: Located[],
  notes: FoundNote[],
): Sentence | null {
  const reading = input.offers[input.inspected]!.reading;
  const members = MEMBERS.flatMap((member) => {
    const note = notes.find((n) => n.role === member);
    return note ? [noteWords(pitchName(note.name))] : [];
  });
  if (members.length === 0) return null;
  const bass = findingsOf(input, input.inspected, "chord.bass_note", "bass");
  const verb = members.length > 1 ? "form" : "forms";
  return sentence(
    `${listWords(members)} ${verb} the chord, ${articled(chordWords(reading))}.`,
    [...from, ...bass],
    notes.filter((note) => note.role !== "nonchord"),
  );
}

/** Puts "a" or "an" before chord words, which begin with a note letter: "an E major triad". */
export function articled(words: string): string {
  return /^[AEF]/.test(words) ? `an ${words}` : `a ${words}`;
}

/** Names the notes heard between the chord tones. */
function nonchordSentence(
  input: ExplanationInput,
  from: Located[],
  notes: FoundNote[],
): Sentence | null {
  const outside = notes.filter((note) => note.role === "nonchord");
  if (outside.length === 0) return null;
  const byPitch = [...new Set(outside.map((note) => pitchName(note.name)))].map((pitch) => {
    const these = outside.filter((note) => pitchName(note.name) === pitch);
    return `${noteWords(pitch)} (${onsetsWords(
      input,
      these.map((note) => note.onset),
    )})`;
  });
  const verb = byPitch.length > 1 ? "are" : "is";
  return sentence(
    `${capitalized(listWords(byPitch))} ${verb} heard between the chord tones.`,
    from,
    outside,
  );
}
