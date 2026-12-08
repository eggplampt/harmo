import type { Cadence, PhraseEnding, Segment } from "../analysisDocument";
import { otherOffers } from "../lanes/otherReadingsLane";
import { cadenceWords, readingInKey } from "./readingWords";

/** Says whether a span's reading is settled, and if not, which reading competes with it. */
export function readingStatusSentence(segment: Segment): string {
  if (segment.status === "Determined") return "Settled: no other reading comes close.";
  const rival = otherOffers(segment)[0]?.offer.reading;
  const named = rival
    ? `${readingInKey(rival)} is nearly as strong`
    : "another reading is nearly as strong";
  return `Open to interpretation: ${named}.`;
}

/** Says how an offered reading that is not the final one relates to the final one. */
export function otherReadingSentence(segment: Segment): string {
  return `One of the other readings offered here. The final reading is ${readingInKey(segment.reading)}.`;
}

/** Says whether a cadence is settled, and if not, how else its arrival may be heard. */
export function cadenceStatusSentence(cadence: Cadence): string {
  if (cadence.status === "Determined")
    return "Settled: no other hearing of this arrival comes close.";
  const other = cadence.alternatives[0]?.cadence;
  return `Open to interpretation: it may also be heard as ${other ? `a ${cadenceWords(other)}` : "no cadence"}.`;
}

/** Says whether a phrase ending is settled, and if not, that it could be placed otherwise. */
export function phraseStatusSentence(ending: PhraseEnding): string {
  if (ending.status === "Determined")
    return "Settled: no other division of the phrases comes close.";
  return "Open to interpretation: dividing the phrases differently is nearly as good.";
}
