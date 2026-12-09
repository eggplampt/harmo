import type { ExpertCadence, ExpertDocument } from "../expertDocument";
import { segmentAt } from "../listening/listening";
import { withArticle } from "../wording/grammar";
import { cadenceKindWords } from "../wording/readingWords";
import type { LaneBox } from "./lane";

/** How long, in quarter notes, the box of a cadence is when no expert label begins at its arrival. */
const UNKNOWN_LENGTH = 1;

/**
 * Builds a box for each cadence or phrase ending that the expert labels, on the chord it arrives on.
 * When they are compared with harmo's readings, a box is marked where no reading offered two bars on, at a moment within
 * a quarter note, hears such a cadence, or ends a phrase.
 */
export function expertCadenceBoxes(expert: ExpertDocument, compares = true): LaneBox[] {
  const labels = expert.analysts[0]?.labels ?? [];
  return (expert.cadences?.labels ?? []).map((cadence) => {
    const agrees = !compares || cadence.is_found;
    const name = cadenceName(cadence);
    const marks = `The expert marks ${expertWords(cadence)} here`;
    return {
      start: cadence.time,
      end: segmentAt(labels, cadence.time)?.end ?? cadence.time + UNKNOWN_LENGTH,
      label: agrees ? (cadence.kind ?? "ending") : `${cadence.kind ?? "ending"} ≠`,
      longLabel: agrees ? name : `${name} ≠ harmo: ${cadence.engine_kind ?? "none"}`,
      hint: compares ? `${marks}; ${engineWords(cadence)}.` : `${marks}.`,
      uncertain: false,
      texture: "plain",
      look: agrees ? "expert-cadence" : "expert-cadence-missed",
    };
  });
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

/** Says what the readings harmo offers two bars on hear where the expert labels a cadence or a phrase ending. */
function engineWords(cadence: ExpertCadence): string {
  const reader = cadence.is_ranked_first
    ? "the reading harmo ranks first two bars on"
    : "a reading harmo offers two bars on, after the first,";
  if (cadence.is_found)
    return `${reader} ${cadence.kind === null ? "ends a phrase there too" : "hears the same"}`;
  if (cadence.engine_kind)
    return `${reader} hears ${withArticle(cadenceKindWords(cadence.engine_kind))}, and none hears the same`;
  const missing = cadence.kind === null ? "ends a phrase" : "hears a cadence";
  return `no reading harmo offers two bars on ${missing} within a quarter note of it`;
}
