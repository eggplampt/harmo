import type { ExpertCadence, ExpertDocument } from "../expertDocument";
import { segmentAt } from "../listening/listening";
import { withArticle } from "../wording/grammar";
import { cadenceKindWords } from "../wording/readingWords";
import type { LaneBox } from "./lane";

/** How long, in quarter notes, the box of a cadence is when no expert label begins at its arrival. */
const UNKNOWN_LENGTH = 1;

/**
 * Builds a box for each cadence or phrase ending that the expert labels, on the chord it arrives on.
 * When they are compared with the reading ranked first at the end, a box is marked where the reading ranked first at the end
 * has no such cadence, or no phrase ending, within a quarter note.
 */
export function expertCadenceBoxes(expert: ExpertDocument, compares = true): LaneBox[] {
  const labels = expert.analysts[0]?.labels ?? [];
  return (expert.cadences?.labels ?? []).map((cadence) => {
    const agrees = !compares || isMatched(cadence);
    const name = cadenceName(cadence);
    const marks = `The expert marks ${expertWords(cadence)} here`;
    return {
      start: cadence.time,
      end: segmentAt(labels, cadence.time)?.end ?? cadence.time + UNKNOWN_LENGTH,
      label: agrees ? (cadence.kind ?? "ending") : `${cadence.kind ?? "ending"} ≠`,
      longLabel: agrees ? name : `${name} ≠ harmo: ${cadence.engine_kind ?? "none"}`,
      hint: compares
        ? `${marks}; harmo's reading ranked first ${engineWords(cadence)}.`
        : `${marks}.`,
      uncertain: false,
      texture: "plain",
      look: agrees ? "expert-cadence" : "expert-cadence-missed",
    };
  });
}

/** Reports whether the reading ranked first at the end has the labeled cadence, of the same type, or the labeled phrase ending. */
export function isMatched(cadence: ExpertCadence): boolean {
  return cadence.is_found && (cadence.kind === null || cadence.engine_kind === cadence.kind);
}

function cadenceName(cadence: ExpertCadence): string {
  if (cadence.kind === null) return "phrase ending";
  return cadence.key ? `${cadence.kind} in ${cadence.key}` : cadence.kind;
}

/** Names in words what the expert labels: "a perfect authentic cadence in G", or "a phrase ending". */
function expertWords(cadence: ExpertCadence): string {
  if (cadence.kind === null) return "a phrase ending";
  const kind = withArticle(cadenceKindWords(cadence.kind));
  return cadence.key ? `${kind} in ${cadence.key}` : kind;
}

/** Says what the reading ranked first at the end has where the expert labels a cadence or a phrase ending. */
function engineWords(cadence: ExpertCadence): string {
  if (isMatched(cadence)) return "has the same";
  if (cadence.engine_kind) return `has ${withArticle(cadenceKindWords(cadence.engine_kind))}`;
  const missing = cadence.kind === null ? "no phrase ending" : "no cadence";
  return `has ${missing} within a quarter note of it`;
}
