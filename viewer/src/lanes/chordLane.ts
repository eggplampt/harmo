import type { AnalysisDocument, Reading } from "../analysisDocument";
import { segmentAt } from "../listening/listening";
import { chordSymbol, chordWords } from "../wording/chordSymbol";
import { readingInKey } from "../wording/readingWords";
import { type Lane, type LaneBox, rowsOfStacks } from "./lane";
import { OPEN_NOTE } from "./numeralStack";

const LANE = { id: "chords", name: "Chords", note: "whatever the key" } as const;

/** What the hover text of every chord in a block adds. */
const OPEN_CHORD_NOTE = " (open to interpretation: these chords are close)";

/** The Roman-numeral boxes of one stack that name the same chord, the best first. */
interface ChordGroup {
  symbol: string;
  boxes: LaneBox[];
}

/**
 * Builds the lane of chords from the stacks of Roman-numeral readings: each chord as a chord symbol,
 * whatever key it is read in. Readings that name the same chord become one box, at the place of the best of them,
 * so a span whose readings differ only in key shows one chord, and a span open between chords shows them in one block.
 */
export function chordLane(document: AnalysisDocument, numeralStacks: LaneBox[][]): Lane {
  const stacks = numeralStacks.map((stack) => chordStack(document, stack));
  return { ...LANE, rows: rowsOfStacks(stacks) };
}

function chordStack(document: AnalysisDocument, stack: LaneBox[]): LaneBox[] {
  const groups = chordGroups(stack);
  const inBlock = groups.filter((group) => group.boxes.some((box) => box.block));
  const isOpen = inBlock.length > 1;
  return groups.map((group) => {
    const place = isOpen ? inBlock.indexOf(group) : -1;
    return chordBox(document, group, blockPlace(place, inBlock.length));
  });
}

/** Groups the boxes of a stack by the chord they name, keeping the order in which the chords first appear. */
function chordGroups(stack: LaneBox[]): ChordGroup[] {
  const groups: ChordGroup[] = [];
  for (const box of stack) {
    const symbol = box.reading ? chordSymbol(box.reading) : "";
    const known = symbol === "" ? undefined : groups.find((group) => group.symbol === symbol);
    if (known) known.boxes.push(box);
    else groups.push({ symbol, boxes: [box] });
  }
  return groups;
}

function blockPlace(place: number, count: number): LaneBox["block"] {
  if (place < 0) return undefined;
  return place === 0 ? "first" : place === count - 1 ? "last" : "middle";
}

function chordBox(document: AnalysisDocument, group: ChordGroup, block: LaneBox["block"]): LaneBox {
  const best = group.boxes[0]!;
  return {
    start: best.start,
    end: best.end,
    label: group.symbol,
    hint: group.symbol === "" ? "" : chordHint(group, block !== undefined),
    uncertain: block === "first",
    texture: best.texture,
    strength: best.strength,
    block,
    revised: best.revised && !isChordKept(document, best),
    selection: best.selection,
    reading: best.reading,
  };
}

/** Says what a chord symbol stands for and which Roman-numeral readings name it. */
function chordHint(group: ChordGroup, isOpen: boolean): string {
  const [best, ...others] = group.boxes;
  const readings = others.flatMap((box) => (box.reading ? [readingInKey(box.reading)] : []));
  const also = readings.length > 0 ? `; also read as ${readings.join(", ")}` : "";
  const read = best!.hint.replace(OPEN_NOTE, "");
  const words = chordWords(best!.reading as Reading);
  return `${group.symbol}: ${words}. Read as ${read}${also}${isOpen ? OPEN_CHORD_NOTE : ""}`;
}

/** Reports whether the final reading has the chord of a held box over the whole of its stretch. */
function isChordKept(document: AnalysisDocument, box: LaneBox): boolean {
  const final = segmentAt(document.segments, box.start);
  if (!final || !box.reading || final.end < box.end) return false;
  return chordSymbol(final.reading) === chordSymbol(box.reading);
}
