import type { FoundNote, RuleFinding } from "../analysisDocument";
import { listWords } from "./grammar";
import { noteWords, pitchName } from "./explanationNotes";
import type { Argument, Located } from "./explanationTypes";
import { has } from "./explanationTypes";

/** How a note outside the chord moves, as a nonchord-tone finding records it: words, the principle that explains it, and the argument. */
export interface NoteFigure {
  /** Words that follow the note's name: "steps straight up to D". */
  words: string;
  /** The principle's key under `chord.ornamental_dissonance`, such as "nonchord_tone.suspension". */
  about: string;
  argument: Argument;
}

const PHRASES: Record<string, string> = {
  followed_by_step: "moves on by step",
  arrival_figure: "resolves over the arriving bass",
  accented: "is accented",
  strong_bass: "is struck in the bass on a strong beat",
  struck_chord: "is struck with the other voices as a whole chord",
};

/** The words for a condition of a nonchord-tone finding, as an argument gives it. */
export function conditionWords(name: string): string | undefined {
  return PHRASES[name];
}

function target(notes: FoundNote[], role: string): FoundNote | undefined {
  return notes.find((note) => note.role === role);
}

/**
 * Describes how one nonchord tone moves, from what the ornamental dissonance rule found. `targets` names
 * the notes moved to when several notes of one figure are described together: "G♯ and B".
 */
export function noteFigure(finding: RuleFinding, plural = false, targets?: string): NoteFigure {
  const notes = finding.found_notes ?? [];
  const from = notes.find((note) => note.role === "nonchord");
  const to = target(notes, "step_to") ?? target(notes, "moves_to");
  const up = from && to ? to.midi > from.midi : false;
  const toName = targets ?? (to ? noteWords(pitchName(to.name)) : "");
  const toWords = toName ? ` to ${toName}` : "";
  const verb = (one: string, many: string) => (plural ? many : one);
  const conditions = finding.conditions ?? [];
  const named = (bears: string) =>
    conditions.filter((c) => c.bears === bears && PHRASES[c.name] !== undefined);
  const argument: Argument = {
    conclusion: "for",
    reasons: named("for"),
    concessions: named("against"),
  };
  const stepped = has(finding, "followed_by_step");
  const heldOver = !has(finding, "attacked");
  if (has(finding, "arrival_figure"))
    return {
      words: `${verb("leans", "lean")} on the new bass and ${verb("resolves", "resolve")} by step${toWords}`,
      about: "nonchord_tone.arrival_figure",
      argument,
    };
  if (heldOver && stepped && !up)
    return {
      words: `${verb("is", "are")} held over from the chord before and ${verb("falls", "fall")} by step${toWords}`,
      about: "nonchord_tone.suspension",
      argument,
    };
  if (stepped)
    return {
      words: `${verb("steps", "step")} straight ${up ? "up" : "down"}${toWords}`,
      about: "nonchord_tone.followed_by_step",
      argument,
    };
  const motion = to
    ? `${verb("leaps", "leap")} ${up ? "up" : "down"}${toWords}`
    : `${verb("does", "do")} not move on by step`;
  return { words: motion, about: "nonchord_tone", argument };
}

/** Joins the words of several figures that are alike: "steps straight up to D". */
export function figuresWords(figures: NoteFigure[]): string {
  return listWords([...new Set(figures.map((figure) => figure.words))]);
}

/**
 * Keeps one nonchord-tone finding for each note outside the chord, where a held note is found in several
 * slices: the first that names the note it moves to, or else the first.
 */
export function oneFindingEachNote(found: Located[]): Located[] {
  const byNote = new Map<string, Located>();
  for (const located of found) {
    const note = target(located.finding.found_notes ?? [], "nonchord");
    if (!note) continue;
    const key = `${note.midi} ${note.part} ${note.onset}`;
    const kept = byNote.get(key);
    if (!kept || (!hasTarget(kept) && hasTarget(located))) byNote.set(key, located);
  }
  return [...byNote.values()];
}

function hasTarget(located: Located): boolean {
  const notes = located.finding.found_notes ?? [];
  return target(notes, "step_to") !== undefined || target(notes, "moves_to") !== undefined;
}
