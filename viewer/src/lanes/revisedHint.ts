import type { AnalysisDocument, HeldSegment } from "../analysisDocument";
import type { Listening } from "../listening/listening";
import { revisionOf } from "../listening/revision";
import { readingInKey } from "../wording/readingWords";

/** Says when a held segment was revised and what the final reading has in its place. */
export function revisedHint(
  document: AnalysisDocument,
  listening: Listening,
  moment: number,
  held: HeldSegment,
): string {
  const revision = revisionOf(document, listening, moment, held);
  const after = listening.slices[revision.heldUntil + 1];
  const when = after ? `Revised at m. ${after.measure}` : "Revised";
  return `${when}: the final reading here is ${finalWords(revision.replacedBy)}.`;
}

/** Names the final reading's chords over a stretch, the key once when they share it. */
export function finalWords(spans: HeldSegment[]): string {
  const keys = new Set(spans.map((span) => span.reading.key));
  if (keys.size !== 1) return spans.map((span) => readingInKey(span.reading)).join(", then ");
  return `${spans.map((span) => span.reading.figure).join(", then ")} in ${[...keys][0]}`;
}
