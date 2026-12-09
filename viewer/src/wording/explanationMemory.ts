import type { Remembered } from "../analysisDocument";
import { awaitedSentence } from "./explanationGoal";
import { onsetsWords } from "./explanationNotes";
import type { ExplanationInput, ExplanationSection } from "./explanationTypes";
import { keyWords } from "./keyWords";

/**
 * Says which key the listener holding the inspected reading remembers as its chord arrives: where that key
 * began, the key before it, and what has confirmed it, as the rules read it; then the dominant chord whose
 * goal it awaits, if any, and whether this chord is that goal.
 */
export function memorySection(input: ExplanationInput): ExplanationSection | null {
  const remembered = input.offers[input.inspected]?.remembered;
  if (!remembered) return null;
  const text = `Up to this chord, the listener has held ${heldWords(input, remembered)}, ${confirmationWords(input, remembered)}.`;
  const source = {
    kind: "memory" as const,
    offer: input.inspected,
    memory: "memory.key_held" as const,
  };
  const held = { text, sources: [source], notes: [] };
  const awaited = awaitedSentence(input, input.inspected);
  return { title: "The key so far", sentences: awaited ? [held, awaited] : [held] };
}

/** Names the key held and since when: "C major since the opening", "F major since m. 1, beat 4, after C major". */
function heldWords(input: ExplanationInput, remembered: Remembered): string {
  const key = keyWords(remembered.key);
  if (!remembered.before) return `${key} since the opening`;
  const since = `${key} since ${onsetsWords(input, [remembered.since], true)}`;
  const home = remembered.before === remembered.home ? ", the home key" : "";
  return `${since}, after ${keyWords(remembered.before)}${home}`;
}

/** Says what confirmed the key held: "confirmed by the authentic cadence arriving on m. 4, beat 1". */
function confirmationWords(input: ExplanationInput, remembered: Remembered): string {
  const confirmation = remembered.confirmed_by;
  if (!confirmation) return "not yet confirmed by a cadence or a phrase ending";
  const place = onsetsWords(input, [confirmation.at], true);
  if (confirmation.kind === "phrase_ending")
    return `confirmed by the phrase ending at the fermata on ${place}`;
  if (confirmation.kind === "authentic_cadence")
    return `confirmed by the authentic cadence arriving on ${place}`;
  return `confirmed by the cadential six-four that resolved to V on ${place}`;
}
