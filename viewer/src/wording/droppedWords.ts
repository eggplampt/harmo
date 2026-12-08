import type { LeftBeam } from "../analysisDocument";

const CAUSE_WORDS: Record<LeftBeam["cause"], string> = {
  beam_width: "stronger readings filled the list of readings the listener keeps in mind",
  chord_hypothesis_width:
    "the listener was already following as many different chords as it keeps in mind, each in a stronger reading, and this reading heard another chord",
};

/** Says in plain words when and why a reading was given up. */
export function droppedWords(left: LeftBeam): string {
  return `Dropped at m. ${left.measure}: ${CAUSE_WORDS[left.cause] ?? left.cause}.`;
}

/** Explains the rules listed for a reading that the listener held and later gave up. */
export function heldRulesNote(heardUpTo: string): string {
  return `Each rule's share of this reading's score as the listener held it, having heard up to ${heardUpTo}: for it to the right, against it to the left. Open a rule for its source.`;
}
