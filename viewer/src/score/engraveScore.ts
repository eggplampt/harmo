import { type RoomMark, withRoomMarks, withoutHarmonyMarks } from "./roomMarks";
import type { TimemapEntry, VerovioToolkit } from "./verovio";

/** A score file as the page carries it: base64 of a compressed MusicXML file, or of MusicXML text in UTF-8. */
export interface ScoreFile {
  base64: string;
  compressed: boolean;
}

/** A score engraved as one unbroken system. */
export interface EngravedScore {
  svg: string;
  timemap: TimemapEntry[];
  /** The written number of each measure, by the id of its element in the drawing. */
  measureNumbers: Map<string, string>;
  /** The ids of the drawn notes, by where they start and their letter and octave (see `noteKey`). */
  noteIds: Map<string, string[]>;
}

/** Names a note by where it starts, in quarter notes, and its letter and octave: "57:C4". */
export function noteKey(onset: number, letter: string, octave: string): string {
  return `${Math.round(onset * 1000) / 1000}:${letter.toUpperCase()}${octave}`;
}

/** Verovio's default share of horizontal space that grows in proportion to duration. */
export const DEFAULT_SPACING = 0.25;

const STAFF_SCALE = 42;

/**
 * Loads a score into the toolkit, without the chord symbols and analysis labels the file may carry:
 * the page shows harmo's reading, and labels printed in the score would be mistaken for it.
 */
export function loadScore(toolkit: VerovioToolkit, file: ScoreFile): void {
  toolkit.setOptions(engravingOptions(DEFAULT_SPACING));
  const loaded = file.compressed
    ? toolkit.loadZipDataBase64(file.base64)
    : toolkit.loadData(decodeText(file.base64));
  if (!loaded) throw new Error("Verovio could not read the score");
}

/**
 * Engraves the loaded score with a given spacing, leaving the room that the marks ask for.
 * Repeats are drawn as written, not played out.
 */
export function engraveScore(
  toolkit: VerovioToolkit,
  spacing: number,
  marks: RoomMark[] = [],
): EngravedScore {
  toolkit.setOptions(engravingOptions(spacing));
  toolkit.loadData(withRoomMarks(withoutHarmonyMarks(toolkit.getMEI()), marks));
  const svg = toolkit.renderToSVG(1);
  const timemap = toolkit.renderToTimemap({ includeMeasures: true, includeRests: true });
  const measureIds = timemap.flatMap((entry) => entry.measureOn ?? []);
  const numberOf = (id: string): [string, string] => [id, toolkit.getElementAttr(id).n ?? ""];
  return {
    svg,
    timemap,
    measureNumbers: new Map(measureIds.map(numberOf)),
    noteIds: noteIdsOf(toolkit, timemap),
  };
}

/** Finds the drawn notes that start at each moment of the timemap, by their letter and octave. */
function noteIdsOf(toolkit: VerovioToolkit, timemap: TimemapEntry[]): Map<string, string[]> {
  const ids = new Map<string, string[]>();
  for (const entry of timemap) {
    for (const id of entry.on ?? []) {
      const { pname, oct } = toolkit.getElementAttr(id);
      if (!pname || oct === undefined) continue;
      const key = noteKey(entry.qstamp, pname, oct);
      ids.set(key, [...(ids.get(key) ?? []), id]);
    }
  }
  return ids;
}

function engravingOptions(spacing: number): Record<string, unknown> {
  return {
    breaks: "none",
    expandNever: true,
    scale: STAFF_SCALE,
    spacingLinear: spacing,
    adjustPageWidth: true,
    adjustPageHeight: true,
    header: "none",
    footer: "none",
    pageMarginLeft: 0,
    pageMarginRight: 20,
    pageMarginTop: 30,
    pageMarginBottom: 20,
  };
}

function decodeText(base64: string): string {
  const bytes = Uint8Array.from(atob(base64), (character) => character.charCodeAt(0));
  return new TextDecoder().decode(bytes);
}
