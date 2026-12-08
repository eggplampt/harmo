import type { Detail } from "../analysisDocument";

const SEGMENTATION_WORDS: Record<Detail["segmentation"], string> = {
  finer: "heard as a shorter chord inside this one",
  coarser: "heard as one longer chord that takes in this one",
  other: "heard with the chord changes placed differently",
};

/** Says in plain words how a reading divides the music differently from the top reading. */
export function detailWords(detail: Detail): string {
  return SEGMENTATION_WORDS[detail.segmentation];
}
