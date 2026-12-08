import type { AnalysisDocument, Cadence } from "../analysisDocument";
import { cadenceKindWords, cadenceWords } from "../wording/readingWords";
import { chordEndAt } from "./chordEndAt";
import { type Lane, type LaneBox, packRows } from "./lane";
import { placeLabel } from "./placeLabel";

/** Builds the cadence lane: a box from the first chord of each cadence to its arrival. */
export function cadenceLane(document: AnalysisDocument): Lane {
  const boxes = document.cadences.top.map((cadence, index) => cadenceBox(document, cadence, index));
  return { id: "cadences", name: "Cadences", rows: packRows(boxes) };
}

function cadenceBox(document: AnalysisDocument, cadence: Cadence, index: number): LaneBox {
  const uncertain = cadence.status === "Interpretive";
  const status = uncertain ? ", open to interpretation" : "";
  return {
    start: cadence.chords[0]?.time ?? cadence.time,
    end: chordEndAt(document, cadence.time),
    label: cadenceWords(cadence),
    hint: `${cadenceKindWords(cadence.kind)} in ${cadence.key}, arriving at ${placeLabel(cadence)}${status}`,
    uncertain,
    texture: "plain",
    mark: cadence.time,
    selection: { kind: "cadence", cadence: index },
  };
}
