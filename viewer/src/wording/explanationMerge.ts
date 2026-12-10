import type { Reading, RevisionRule } from "../analysisDocument";
import { readingName } from "./explanationNotes";

/**
 * Where an interpretation that held a reading was dropped because a new chord began there after another
 * interpretation. The search lets a new chord follow only the interpretation that leads into it best: the one
 * whose score, with how well its last chord closes and how well it moves to the new chord, is highest. The
 * interpretation that held the reading could then only hear its own chord go on over the new music.
 */
export interface Merge {
  /** Where the new chord began. */
  time: number;
  measure: string;
  /** The new chord as the interpretation ranked first there heard it. */
  opened: Reading;
  /** How the interpretation that the new chord followed heard the moment. */
  after: Reading;
  /** How much better that interpretation led into the new chord than the one that held the reading. */
  gap: number;
  /**
   * Each rule's share of that gap, positive where it favours the interpretation the new chord followed;
   * `to` holds what it found there, `from` what it found in the interpretation that held the reading.
   */
  rules: RevisionRule[];
}

/** Says that a new chord begins, and how it is heard, as a clause. */
export function newChordWords(merge: Merge): string {
  return `a new chord begins, heard as ${readingName(merge.opened)}`;
}

/**
 * Says why an interpretation that no new chord followed fell behind: a new chord follows only the
 * interpretation that leads into it best, and here that was another one, by the merge's gap.
 */
export function mergeWords(merge: Merge, name: string): string {
  const rule =
    "The search lets a new chord follow only the interpretation that leads into it best, counting how well each one's last chord closes and how well it moves to the new one, so an interpretation that no new chord follows can only hear its own chord go on over the new music.";
  const followed = `Here the new chord follows the interpretation that hears this moment as ${readingName(merge.after)}, which leads into it ${merge.gap.toFixed(2)} better than the one that hears it as ${name}.`;
  return `${rule} ${followed}`;
}
