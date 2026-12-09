import { countWords } from "./grammar";

/** Says how many rules were consulted without moving a reading's score. */
export function silentRulesSentence(count: number): string {
  return count === 1
    ? "1 more rule was consulted and did not move the score."
    : `${count} more rules were consulted and did not move the score.`;
}

/** Names the rules folded away under the ones shown, which mattered less. */
export function moreRulesWords(count: number): string {
  return `${countWords(count, "more rule")} with a smaller share`;
}

/** Names the readings that the listener considered at a place and gave up. */
export function givenUpSummary(count: number): string {
  return `${countWords(count, "reading")} considered here and given up`;
}

/** Says when the readings offered for a span were taken, and how they are listed. */
export function offeredNote(lag: number): string {
  return `As they stood ${countWords(lag, "quarter note")} after the chord began, in the order of their scores, each with its chord and how far it stood behind.`;
}
