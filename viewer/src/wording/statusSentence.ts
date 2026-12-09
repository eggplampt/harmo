import type { AnalysisDocument, Cadence, PhraseEnding, Segment } from "../analysisDocument";
import { keepsOpen, offersBeside } from "../lanes/numeralStack";
import { listWords } from "./grammar";
import { cadenceInKeyWords, readingInKey } from "./readingWords";

/** Says whether a span is settled, and if not, which readings it is open between. */
export function readingStatusSentence(document: AnalysisDocument, segment: Segment): string {
  if (segment.status === "Determined")
    return "Settled: no other Roman-numeral reading comes close.";
  const close = offersBeside(segment.offered, segment.reading).filter(({ offer }) =>
    keepsOpen(document, offer),
  );
  if (close.length === 0)
    return "Open to interpretation: another Roman-numeral reading comes close.";
  const names = [segment.reading, ...close.map(({ offer }) => offer.reading)].map(readingInKey);
  return `Open to interpretation: the Roman-numeral readings ${listWords(names)} are close.`;
}

/** Says how an offered reading that is not ranked first relates to the one that is. */
export function otherReadingSentence(segment: Segment): string {
  return `This is one of the other Roman-numeral readings offered here; the one ranked first once the whole piece is heard is ${readingInKey(segment.reading)}.`;
}

/** Says whether a cadence is settled, and if not, how else its arrival may be heard. */
export function cadenceStatusSentence(cadence: Cadence): string {
  if (cadence.status === "Determined")
    return "Settled: no other reading of this cadence comes close.";
  const other = cadence.alternatives[0]?.cadence;
  return other
    ? `Open to interpretation: this arrival could also be heard as ${cadenceInKeyWords(other)}.`
    : "Open to interpretation: this arrival could also be heard as no cadence at all.";
}

/** Says whether a phrase ending is settled, and if not, that it could be placed otherwise. */
export function phraseStatusSentence(ending: PhraseEnding): string {
  if (ending.status === "Determined")
    return "Settled: no other reading of this phrase ending comes close.";
  return "Open to interpretation: another reading of where the phrase ends is nearly as good.";
}
