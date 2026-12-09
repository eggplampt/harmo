import type { Condition } from "../analysisDocument";
import { chordSymbol } from "./chordSymbol";
import { conditionWords, noteFigure } from "./explanationFigures";
import { capitalized, listWords } from "./grammar";
import {
  articled,
  distinctNotes,
  noteWords,
  onsetsWords,
  pitchName,
  readingName,
  shareWords,
} from "./explanationNotes";
import type { Question } from "./explanationQuestions";
import { hasSeventh } from "./explanationQuestions";
import {
  type Argument,
  type ExplanationInput,
  type ExplanationSection,
  type Located,
  type Sentence,
  because,
  findingsOf,
  sentence,
} from "./explanationTypes";

/** Writes the section on whether a note is the chord's seventh or a note outside the chord. */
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
  const root = noteWords(input.offers[seventh]!.reading.root ?? "");
  const sentences = [
    asNonchordSentence(input, triad, pitch),
    asSeventhSentence(input, evidence, root),
    settleSentence(evidence, noteWords(pitch), root),
  ].filter((item): item is Sentence => item !== null);
  return { title: `Is the ${noteWords(pitch)} a seventh?`, sentences };
}

/** Says how the triad reading hears the notes of that pitch: their places, how they move on, and why. */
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
  const notes = distinctNotes(
    found.flatMap((l) => l.finding.found_notes!.filter((n) => n.role === "nonchord")),
  );
  const plural = notes.length > 1;
  const figure = noteFigure(found[0]!.finding, plural);
  const reading = input.offers[triad]!.reading;
  const pronoun = plural ? "they" : "it";
  const concessions = figure.argument.concessions.flatMap((c) => conditionWords(c.name) ?? []);
  const although = concessions.length > 0 ? `, although ${pronoun} ${listWords(concessions)}` : "";
  const subject = `the ${noteWords(pitch)}${plural ? "s" : ""} on ${onsetsWords(
    input,
    notes.map((n) => n.onset),
  )}`;
  const text = `Heard as a triad, ${chordSymbol(reading)} (${readingName(reading)}), ${subject} ${plural ? "are notes" : "is a note"} outside the chord: ${pronoun} ${figure.words}${although}.`;
  const made = sentence(text, found, notes);
  return {
    ...because(input, made, "chord.ornamental_dissonance", figure.about),
    argument: figure.argument,
  };
}

/** The words for each condition of the seventh rule, given the note's share of the chord and its root. */
function seventhWords(condition: Condition, share: string, root: string): string | undefined {
  return {
    short: `sounds for ${share} of the chord`,
    long_enough: `sounds for ${share} of the chord`,
    never_struck_with_root: `is never struck together with the ${root}`,
    struck_with_root: `is struck together with the ${root}`,
    leap: "is reached or left by a leap",
  }[condition.name];
}

/** Says what the seventh rule found about the note, and which way each thing it found points. */
function asSeventhSentence(input: ExplanationInput, evidence: Located, root: string): Sentence {
  const { conditions = [], found_notes: notes = [], values = {} } = evidence.finding;
  const decisive = conditions.find(
    (c) => c.name === "struck_with_root" || c.name === "long_enough",
  );
  const conclusion = decisive ? "for" : "against";
  const share = shareWords(Number(values.heard ?? 0), Number(values.duration ?? 1));
  const named = (list: Condition[]) => list.flatMap((c) => seventhWords(c, share, root) ?? []);
  const argument: Argument = {
    conclusion,
    reasons: conditions.filter((c) => c.bears === conclusion && seventhWords(c, share, root)),
    concessions: conditions.filter(
      (c) => c.bears !== conclusion && c.bears !== "neither" && seventhWords(c, share, root),
    ),
  };
  const distinct = distinctNotes(notes);
  const plural = distinct.length > 1;
  const pitch = noteWords(pitchName(distinct[0]?.name ?? ""));
  const where = onsetsWords(
    input,
    distinct.map((n) => n.onset),
  );
  const symbol = chordSymbol(evidence.reading);
  const result =
    conclusion === "for"
      ? `so it can be heard as the chord's seventh, which makes the chord ${symbol}`
      : `so it is more easily heard as a note outside the chord than as the seventh of ${symbol}`;
  const concessions = named(argument.concessions);
  const although = concessions.length > 0 ? `, even though it ${listWords(concessions)}` : "";
  const subject = plural ? `The ${pitch} (${where})` : `The ${pitch} on ${where}`;
  const text = `${subject} ${listWords(named(argument.reasons))}, ${result}${although}.`;
  const about = `seventh.${decisive?.name ?? "short"}`;
  return {
    ...because(input, sentence(text, [evidence], notes), "chord.seventh_evidence", about),
    argument,
  };
}

/** Says what would settle the question, from the conditions under which the seventh rule counts a seventh. */
function settleSentence(evidence: Located, pitch: string, root: string): Sentence | null {
  const names = (evidence.finding.conditions ?? []).map((c) => c.name);
  if (names.includes("struck_with_root") || names.includes("long_enough")) return null;
  return sentence(
    `${capitalized(articled(pitch))} held for at least half the chord, or struck together with the ${root}, would make it the seventh.`,
    [evidence],
  );
}
