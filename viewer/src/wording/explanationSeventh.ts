import type { FoundNote } from "../analysisDocument";
import { chordSymbol } from "./chordSymbol";
import { articled } from "./explanationChord";
import { capitalized, listWords } from "./grammar";
import { notesAtWords, noteWords, pitchName } from "./explanationNotes";
import type { Question } from "./explanationQuestions";
import { hasSeventh } from "./explanationQuestions";
import {
  type ExplanationInput,
  type ExplanationSection,
  type Located,
  type Sentence,
  findingsOf,
  sentence,
} from "./explanationTypes";

/** Writes the section on whether a note is the chord's seventh or a note between chord tones. */
export function seventhSection(
  input: ExplanationInput,
  question: Question,
): ExplanationSection | null {
  const [a, b] = question.pair;
  const [triad, seventh] = hasSeventh(input.offers[a]!.reading) ? [b, a] : [a, b];
  const evidence = findingsOf(input, seventh, "chord.seventh_evidence", "seventh")[0];
  const sevenths = evidence?.finding.found_notes ?? [];
  const pitch = sevenths[0] && pitchName(sevenths[0].name);
  if (!evidence || !pitch) return null;
  const seventhReading = input.offers[seventh]!.reading;
  const root = noteWords(seventhReading.root ?? "");
  const sentences = [
    asNonchordSentence(input, triad, pitch),
    asSeventhSentence(input, evidence, root),
    settleSentence(evidence, noteWords(pitch), root),
  ].filter((item): item is Sentence => item !== null);
  return { title: `Is the ${noteWords(pitch)} a seventh?`, sentences };
}

/** Says how the triad reading hears the notes of that pitch: their places and how they move on. */
function asNonchordSentence(
  input: ExplanationInput,
  triad: number,
  pitch: string,
): Sentence | null {
  const found = findingsOf(input, triad, "chord.ornamental_dissonance", "nonchord_tone").filter(
    (located) =>
      located.finding.found_notes?.some(
        (n) => n.role === "nonchord" && pitchName(n.name) === pitch,
      ),
  );
  if (found.length === 0) return null;
  const notes = found.flatMap((l) => l.finding.found_notes!.filter((n) => n.role === "nonchord"));
  const reading = input.offers[triad]!.reading;
  const motion = motionWords(found);
  const described = `${capitalized(notesAtWords(input, notes))}${motion ? ` ${motion}` : ""}.`;
  const heard = `Heard that way, it is a note between chord tones, and the chord is a plain triad, ${chordSymbol(reading)}.`;
  return sentence(`${described} ${heard}`, found, notes);
}

/** Describes how nonchord tones move on, from the conditions their findings record, for one note or several. */
export function motionWords(found: Located[], plural = false): string {
  const conditions = new Set(found.flatMap((l) => l.finding.conditions ?? []));
  const targets = found.flatMap((l) => stepTargets(l.finding.found_notes ?? []));
  const verb = (one: string, many: string) => (plural ? many : one);
  const parts: string[] = [];
  if (conditions.has("arrival_figure"))
    parts.push(verb("leans", "lean") + " on the chord from the beat");
  else if (conditions.has("accented")) parts.push(verb("falls", "fall") + " on the beat");
  if (targets.length > 0) {
    const up = targets.every((t) => t.up);
    const names = [...new Set(targets.map((t) => noteWords(pitchName(t.note.name))))];
    parts.push(`${verb("steps", "step")} straight ${up ? "up" : "down"} to ${listWords(names)}`);
  } else if (!conditions.has("followed_by_step")) {
    parts.push(verb("does not move on by step", "do not move on by step"));
  }
  return listWords(parts);
}

function stepTargets(notes: FoundNote[]): { note: FoundNote; up: boolean }[] {
  const from = notes.find((note) => note.role === "nonchord");
  return notes
    .filter((note) => note.role === "step_to")
    .map((note) => ({ note, up: from !== undefined && note.midi > from.midi }));
}

/** Says what the seventh rule found about the note: how long it sounds, and whether it is struck with the root. */
function asSeventhSentence(input: ExplanationInput, evidence: Located, root: string): Sentence {
  const { conditions = [], found_notes: notes = [] } = evidence.finding;
  const named = notesAtWords(input, notes);
  const symbol = chordSymbol(evidence.reading);
  if (conditions.includes("struck_with_root"))
    return sentence(
      `${capitalized(named)} is struck together with the ${root}, which makes it part of the chord: ${symbol}.`,
      [evidence],
      notes,
    );
  const facts = [
    conditions.includes("long_enough")
      ? "sounds for at least half the chord"
      : "sounds for less than half the chord",
    `is never struck together with the ${root}`,
  ];
  if (conditions.includes("leap")) facts.push("is reached or left by a leap");
  const listener = conditions.includes("long_enough")
    ? `So it can be heard as part of the chord, which makes it ${symbol}.`
    : `A listener who hears it as part of the chord hears ${symbol} instead.`;
  const subject = notes.length > 1 ? `${capitalized(named)}, taken together,` : capitalized(named);
  return sentence(`${subject} ${listWords(facts)}. ${listener}`, [evidence], notes);
}

/** Says what would settle the question, from the conditions under which the seventh rule counts a seventh. */
function settleSentence(evidence: Located, pitch: string, root: string): Sentence | null {
  const conditions = evidence.finding.conditions ?? [];
  if (conditions.includes("struck_with_root") || conditions.includes("long_enough")) return null;
  return sentence(
    `${capitalized(articled(pitch))} held for at least half the chord, or struck together with the ${root}, would settle it as a seventh.`,
    [evidence],
  );
}
