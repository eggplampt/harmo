import type { AnalysisDocument, HeldSegment, Segment } from "../analysisDocument";
import { segmentAt } from "../listening/listening";
import { type Heard, heardUntil } from "./heard";
import { type Lane, type LaneBox, mergeAdjacent } from "./lane";

/** The length in quarter notes from which a stretch has room for a key name in words. */
const ROOM_FOR_WORDS = 2;

/**
 * Builds the key lane: a band per stretch in one key and, in a second row,
 * the rival key wherever the key is open.
 * For the listener at a moment, the bands follow the segments held then,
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
  return {
    id: "key",
    name: "Key",
    rows: [mergeAdjacent(segments.map(keyBand)), mergeAdjacent(rivals)],
  };
}

/** Spells out a key name: "G major" for G, "E minor" for e. */
export function keyWords(key: string): string {
  const isMinor = key[0] === key[0]?.toLowerCase();
  return `${key[0]?.toUpperCase()}${key.slice(1)} ${isMinor ? "minor" : "major"}`;
}

/** Returns the key that competes with the key shown for a span where the span's key is open. */
export function rivalKey(segment: Segment, shownKey: string): string | undefined {
  const status = segment.key_status;
  if (!status?.open || !status.rival) return undefined;
  return [status.leading_key, status.rival.key].find((key) => key !== shownKey);
}

function keyBand(segment: HeldSegment): LaneBox {
  const label = keyWords(segment.reading.key);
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
