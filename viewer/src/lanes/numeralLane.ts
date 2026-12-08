import type { AnalysisDocument, HeldSegment, Segment } from "../analysisDocument";
import { segmentAt } from "../listening/listening";
import { isKept } from "../listening/revision";
import { isSameReading, readingInKey } from "../wording/readingWords";
import { type Heard, heardUntil } from "./heard";
import type { Lane, LaneBox } from "./lane";
import { placeLabel } from "./placeLabel";
import { boxesUnder, topBox } from "./numeralStack";
import { revisedHint } from "./revisedHint";

const LANE = { id: "numerals", name: "Roman numerals", note: "best first" } as const;

/**
 * Builds the lane of Roman numerals: for each span one stack of Roman-numeral readings (a key and a Roman numeral), the best in the first row.
 * For the final reading the first row holds its spans.
 * For the listener at a moment it holds the segments held then, with the readings
 * that had been offered by then stacked under the music they were offered for.
 */
export function numeralLane(document: AnalysisDocument, heard: Heard): Lane {
  const stacks = heard
    ? heardStacks(document, heard)
    : document.segments.map((span, index) => finalStack(document, span, index));
  const depth = Math.max(1, ...stacks.map((stack) => stack.length));
  const rows = Array.from({ length: depth }, (_, row) =>
    stacks.flatMap((stack) => stack[row] ?? []).filter((box) => box.label !== ""),
  );
  return { ...LANE, rows };
}

function finalStack(document: AnalysisDocument, span: Segment, index: number): LaneBox[] {
  const under = boxesUnder(document, span, index, span);
  const hint = `${readingInKey(span.reading)}, ${placeLabel(span)}`;
  const top = {
    segment: span,
    selection: { kind: "reading", span: index, offer: null } as const,
    hint,
  };
  const isOpen = span.status === "Interpretive";
  return [
    topBox(
      top,
      isOpen,
      under.some((box) => box.block),
    ),
    ...(isOpen ? under : under.map(apart)),
  ];
}

/** Takes a box out of a block, for a span that the engine does not mark as open. */
function apart(box: LaneBox): LaneBox {
  return { ...box, block: undefined };
}

/** Builds a stack per held segment, then lays the readings offered so far under the music they belong to. */
function heardStacks(document: AnalysisDocument, heard: NonNullable<Heard>): LaneBox[][] {
  const held = heard.listening.held[heard.slice] ?? [];
  const stacks = new Map<HeldSegment, LaneBox[]>(held.map((segment) => [segment, []]));
  const loose: LaneBox[][] = [];
  document.segments.forEach((span, index) => {
    if (span.offered.beam_slice > heard.slice || span.start >= heardUntil(heard)) return;
    const top = segmentAt(held, span.start);
    if (!top) return;
    const under = boxesUnder(document, span, index, top);
    if (top.start === span.start && top.end === span.end) stacks.get(top)!.push(...under);
    else loose.push([emptyRow(span), ...under.map(apart)]);
  });
  const tops = held.map((segment, index) => {
    const under = stacks.get(segment)!;
    const top = heldTop(document, heard, segment, index);
    return [
      topBox(
        top,
        under.some((box) => box.block),
        true,
      ),
      ...under,
    ];
  });
  return [...tops, ...loose];
}

/** A placeholder that keeps readings offered under part of a held chord out of the first row. */
function emptyRow(span: Segment): LaneBox {
  return {
    start: span.start,
    end: span.end,
    label: "",
    hint: "",
    uncertain: false,
    texture: "plain",
  };
}

function heldTop(
  document: AnalysisDocument,
  heard: NonNullable<Heard>,
  segment: HeldSegment,
  index: number,
) {
  const spanIndex = document.segments.findIndex(
    (span) => span.start === segment.start && isSameReading(span.reading, segment.reading),
  );
  const kept = isKept(document, segment);
  const name = `${readingInKey(segment.reading)}, m. ${measureOf(heard, segment.start)}`;
  if (kept)
    return {
      segment,
      hint: name,
      selection: { kind: "reading", span: spanIndex, offer: null } as const,
    };
  const hint = `${name}. ${revisedHint(document, heard.listening, heard.slice, segment)}`;
  return {
    segment,
    hint,
    revised: true,
    selection: { kind: "held", moment: heard.slice, index } as const,
  };
}

function measureOf(heard: NonNullable<Heard>, time: number): string {
  return heard.listening.slices.findLast((slice) => slice.start <= time)?.measure ?? "";
}
