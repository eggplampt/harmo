import type { Detail } from "../analysisDocument";

const HINT_WORDS: Record<Detail["segmentation"], string> = {
  finer: "heard as a shorter chord within the chord of the reading ranked first",
  coarser: "heard as one longer chord that takes in the chord of the reading ranked first",
  other: "heard with the chord changes placed differently from the reading ranked first",
};

const SENTENCE_STARTS: Record<Detail["segmentation"], string> = {
  finer: "This reading hears a shorter chord within the chord of the reading ranked first",
  coarser:
    "This reading hears one longer chord that takes in the chord of the reading ranked first",
  other: "This reading places the chord changes differently from the reading ranked first",
};

/** Says in a few words, to follow a reading's name, how it divides the music differently from the reading ranked first. */
export function detailWords(detail: Detail): string {
  return HINT_WORDS[detail.segmentation] ?? "heard with the chords divided differently";
}

/**
 * Says in a sentence how a reading divides the music differently from the reading ranked first,
 * followed by the analysis's own account of the two chords.
 */
export function detailSentence(detail: Detail): string {
  const start =
    SENTENCE_STARTS[detail.segmentation] ??
    "This reading divides the music into chords differently from the reading ranked first";
  return `${start}: ${detail.role}.`;
}
