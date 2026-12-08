import type { AnalysisDocument, Segment } from "../analysisDocument";
import { type Lane, type LaneBox, mergeAdjacent } from "./lane";

/**
 * Builds the key lane: a band per stretch in one key and, in a second row,
 * the rival key wherever the key is open.
 */
export function keyLane(document: AnalysisDocument): Lane {
  const bands = mergeAdjacent(document.segments.map(keyBand));
  const rivals = mergeAdjacent(document.segments.flatMap(rivalBand));
  return { id: "key", name: "Key", rows: [bands, rivals] };
}

/** The length in quarter notes from which a stretch has room for a key name in words. */
const ROOM_FOR_WORDS = 2;

/** Spells out a key name: "G major" for G, "E minor" for e. */
export function keyWords(key: string): string {
  const isMinor = key[0] === key[0]?.toLowerCase();
  return `${key[0]?.toUpperCase()}${key.slice(1)} ${isMinor ? "minor" : "major"}`;
}

/** Returns the key that competes with the span's own where its key is open. */
export function rivalKey(segment: Segment): string | undefined {
  const status = segment.key_status;
  if (!status?.open || !status.rival) return undefined;
  return [status.leading_key, status.rival.key].find((key) => key !== segment.reading.key);
}

function keyBand(segment: Segment): LaneBox {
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

function rivalBand(segment: Segment, span: number): LaneBox[] {
  const rival = rivalKey(segment);
  if (!rival) return [];
  const isBrief = segment.end - segment.start < ROOM_FOR_WORDS;
  const label = isBrief ? `or ${rival}` : `or ${keyWords(rival)}`;
  const hint = `The key is open here: ${keyWords(segment.reading.key)} or ${keyWords(rival)}`;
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
