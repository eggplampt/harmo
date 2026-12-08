import type { AnalysisDocument, HeldSegment, Segment } from "../analysisDocument";
import { segmentAt } from "../listening/listening";
import { type Heard, heardUntil } from "./heard";
import { keyWords } from "../wording/keyWords";
import { type Lane, type LaneBox, mergeAdjacent } from "./lane";
import { type NestedKey, homeKeyOf, nestedKeyBoxes, nestedKeysAt } from "./nestedKeys";
import { pivotBoxes } from "./pivotBoxes";

/** The length in quarter notes from which a stretch has room for a key name in words. */
const ROOM_FOR_WORDS = 2;

/**
 * Builds the key lane: a band per stretch in one key, inside the bands the tonicizations,
 * which turn toward another key without leaving the key around them, in a third row the rival key
 * wherever the key is open, and in a fourth row the pivot chords of the key changes.
 * For the listener at a moment, the bands and the tonicizations follow the segments held then,
 * and the rival keys are those of the spans whose readings had been offered by then.
 */
export function keyLane(document: AnalysisDocument, heard: Heard): Lane {
  const segments = heard ? (heard.listening.held[heard.slice] ?? []) : document.segments;
  const wasOffered = (span: Segment) =>
    !heard || (span.offered.beam_slice <= heard.slice && span.start < heardUntil(heard));
  const keyAt = (span: Segment) => segmentAt(segments, span.start)?.reading.key ?? span.reading.key;
  const rivals = document.segments.flatMap((span, index) =>
    wasOffered(span) ? rivalBand(span, index, keyAt(span)) : [],
  );
  const nested = nestedKeysAt(document, heard);
  return {
    id: "key",
    name: "Key",
    rows: [
      mergeAdjacent(segments.map((segment) => keyBand(segment, nested))),
      nestedKeyBoxes(nested),
      mergeAdjacent(rivals),
      pivotBoxes(document, heard, nested),
    ],
    nestedRow: hasTonicizations(document) ? NESTED_ROW : undefined,
  };
}

/** The index of the Key lane's row of tonicizations, which are drawn inside the bands of the row above. */
export const NESTED_ROW = 1;

/** Reports whether any reading of the piece, final or held at some moment, has a tonicization. */
function hasTonicizations(document: AnalysisDocument): boolean {
  const { top = [], held = [] } = document.tonicizations ?? {};
  return top.length + held.length > 0;
}

/** Returns the key that competes with the key shown for a span where the span's key is open. */
export function rivalKey(segment: Segment, shownKey: string): string | undefined {
  const status = segment.key_status;
  if (!status?.open || !status.rival) return undefined;
  return [status.leading_key, status.rival.key].find((key) => key !== shownKey);
}

/** Builds the band under a segment, in the key around it where the segment lies in a tonicization. */
function keyBand(segment: HeldSegment, nested: NestedKey[]): LaneBox {
  const label = keyWords(homeKeyOf(segment, nested));
  return {
    start: segment.start,
    end: segment.end,
    label,
    hint: label,
    uncertain: false,
    texture: "plain",
  };
}

function rivalBand(segment: Segment, span: number, shownKey: string): LaneBox[] {
  const rival = rivalKey(segment, shownKey);
  if (!rival) return [];
  const isBrief = segment.end - segment.start < ROOM_FOR_WORDS;
  const label = isBrief ? `or ${rival}` : `or ${keyWords(rival)}`;
  const hint = `The key is open here: ${keyWords(shownKey)} or ${keyWords(rival)}`;
  const selection = { kind: "reading", span, offer: null } as const;
  return [
    {
      start: segment.start,
      end: segment.end,
      label,
      hint,
      uncertain: true,
      texture: "hatched",
      selection,
    },
  ];
}
