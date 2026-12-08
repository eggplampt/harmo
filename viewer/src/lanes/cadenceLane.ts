import type { AnalysisDocument, Cadence, CadencePlace, HeldCadence } from "../analysisDocument";
import { cadencesHeldAt, finalCadenceOf, givenUpAfter } from "../listening/heldCadences";
import { cadenceKindWords, cadenceWords } from "../wording/readingWords";
import { chordEndAt } from "./chordEndAt";
import type { Heard } from "./heard";
import { type Lane, type LaneBox, packRows } from "./lane";
import { placeLabel } from "./placeLabel";

/** How far before its arrival, in quarter notes, the box of a cadence begins when its chords are not known. */
const UNKNOWN_APPROACH = 1;

/**
 * Builds the cadence lane: a box from the first chord of each cadence to its arrival.
 * For the final reading it adds, as traces, the cadences heard at the time and given up.
 * For the listener at a moment it shows the cadences held then.
 */
export function cadenceLane(document: AnalysisDocument, heard: Heard): Lane {
  const boxes = heard ? heardBoxes(document, heard) : finalBoxes(document);
  return { id: "cadences", name: "Cadences", rows: packRows(boxes) };
}

function finalBoxes(document: AnalysisDocument): LaneBox[] {
  const foundLater = new Set(document.cadences.only_in_top.map((cadence) => cadence.slice));
  const kept = document.cadences.top.map((cadence, index) =>
    cadenceBox(document, cadence, index, foundLater.has(cadence.slice)),
  );
  const givenUp = document.cadences.only_held_at_moment.map((cadence) => ({
    ...looseBox(document, cadence),
    label: `(${cadenceWords(cadence)})`,
    longLabel: `${cadenceWords(cadence)} heard then, revised`,
    hint: `${cadenceWords(cadence)} at ${placeLabel(cadence)}: heard as a cadence at the time, revised later`,
    ghost: true,
  }));
  return [...kept, ...givenUp];
}

function heardBoxes(document: AnalysisDocument, heard: NonNullable<Heard>): LaneBox[] {
  const lastSlice = heard.listening.slices.length - 1;
  return cadencesHeldAt(document, heard.slice).map(({ cadence, index }) => {
    const final = finalCadenceOf(document, cadence);
    if (final) return cadenceBox(document, final.cadence, final.index, false);
    const hint = `${cadenceWords(cadence)} at ${placeLabel(cadence)}. ${givenUpWords(heard, cadence, lastSlice)}`;
    const selection = { kind: "heldCadence", cadence: index } as const;
    return { ...looseBox(document, cadence), hint, revised: true, selection };
  });
}

/** Says when the listener gave a held cadence up. */
export function givenUpWords(
  heard: NonNullable<Heard>,
  cadence: HeldCadence,
  lastSlice: number,
): string {
  const last = givenUpAfter(cadence, lastSlice);
  const after = last === undefined ? undefined : heard.listening.slices[last + 1];
  return after
    ? `Revised at m. ${after.measure}: the final reading has no cadence here.`
    : "The final reading has no cadence here.";
}

function cadenceBox(
  document: AnalysisDocument,
  cadence: Cadence,
  index: number,
  foundLater: boolean,
): LaneBox {
  const uncertain = cadence.status === "Interpretive";
  const status = uncertain ? ", open to interpretation" : "";
  const later = foundLater ? ". Not heard as a cadence at the time, found later" : "";
  return {
    start: cadence.chords[0]?.time ?? cadence.time,
    end: chordEndAt(document, cadence.time),
    label: cadenceWords(cadence),
    hint: `${cadenceKindWords(cadence.kind)} in ${cadence.key}, arriving at ${placeLabel(cadence)}${status}${later}`,
    uncertain,
    texture: "plain",
    mark: cadence.time,
    selection: { kind: "cadence", cadence: index },
  };
}

/** Builds the box of a cadence whose chords the document does not list. */
function looseBox(document: AnalysisDocument, cadence: CadencePlace): LaneBox {
  return {
    start: Math.max(0, cadence.time - UNKNOWN_APPROACH),
    end: chordEndAt(document, cadence.time),
    label: cadenceWords(cadence),
    hint: "",
    uncertain: false,
    texture: "dashed",
    mark: cadence.time,
  };
}
