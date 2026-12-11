import type { AnalysisDocument, HeldSegment, KeyStatus, Segment } from "../analysisDocument";
import { offeredBy } from "../listening/listening";
import {
  committedKeyHint,
  keyOpenHint,
  leadingKeyHint,
  rivalKeyLabel,
} from "../wording/committedKeyWords";
import { keyWords } from "../wording/keyWords";
import type { Heard } from "./heard";
import { type HeldKeys, type KeyBand, heldKeysAt } from "./heldKeys";
import { type Lane, type LaneBox, mergeAdjacent, packRows } from "./lane";
import { type NestedKey, homeKeyOf, nestedKeyBoxes, nestedKeysAt } from "./nestedKeys";
import { offeredBoxes } from "./offeredBoxes";
import { pivotBoxes } from "./pivotBoxes";

/**
 * Builds the key lane: a band per stretch in one key, inside the bands the tonicizations,
 * which turn toward another key without leaving the key around them, in a third row the rival key
 * wherever another key is close, in a fourth row the pivot chords of the key changes, and below them the key changes
 * and tonicizations that the readings offered hear and the reading shown does not.
 * For the reading ranked first at the end the bands are its keys.
 * For the listener at a moment the bands are the committed key, which changes only when another key
 * leads it clearly, and the rival is the key that leads at the time or the one that keeps the key open.
 */
export function keyLane(document: AnalysisDocument, heard: Heard): Lane {
  const offered = offeredBoxes(document, heard).keys;
  const rows = [
    ...(heard ? heldRows(document, heard) : finalRows(document)),
    ...(offered.length > 0 ? packRows(offered) : []),
  ];
  return {
    id: "key",
    name: "Key",
    rows,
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

function finalRows(document: AnalysisDocument): LaneBox[][] {
  const nested = nestedKeysAt(document, undefined);
  const rivals = document.segments.flatMap((span, index) =>
    openKeyBox(span, span.key_status, span.reading.key, {
      kind: "reading",
      span: index,
      offer: null,
    }),
  );
  return [
    mergeAdjacent(document.segments.map((segment) => keyBand(segment, nested))),
    nestedKeyBoxes(nested),
    mergeAdjacent(rivals),
    pivotBoxes(document, undefined, nested),
  ];
}

function heldRows(document: AnalysisDocument, heard: NonNullable<Heard>): LaneBox[][] {
  const held = heard.listening.held[heard.slice] ?? [];
  const keys = heldKeysAt(document, heard);
  const bands =
    keys.bands.length > 0
      ? keys.bands.map(committedBand)
      : mergeAdjacent(held.map((segment) => keyBand(segment, [])));
  return [
    bands,
    nestedKeyBoxes(keys.nested),
    mergeAdjacent(
      [...leadingKeyBoxes(keys.bands), ...openKeyBoxes(heard, held, keys)].sort(
        (a, b) => a.start - b.start,
      ),
    ),
    pivotBoxes(document, heard, keys.nested),
  ];
}

/** Builds the band of a committed key. */
function committedBand(band: KeyBand): LaneBox {
  return {
    start: band.start,
    end: band.end,
    label: keyWords(band.key),
    hint: committedKeyHint(band.key),
    uncertain: false,
    texture: "plain",
    selection: { kind: "heldKey", slice: band.stretches[0]!.slice },
  };
}

/** Builds a box wherever another key led at the time without leading clearly, so that the listener kept the band's key. */
function leadingKeyBoxes(bands: KeyBand[]): LaneBox[] {
  return bands.flatMap((band) =>
    band.stretches
      .filter((stretch) => stretch.leading !== stretch.key)
      .map((stretch) => ({
        start: stretch.start,
        end: stretch.end,
        label: rivalKeyLabel(stretch.leading, stretch.end - stretch.start),
        hint: leadingKeyHint(stretch.key, stretch.leading),
        uncertain: false,
        texture: "hatched" as const,
        selection: { kind: "heldKey", slice: band.stretches[0]!.slice } as const,
      })),
  );
}

/** Builds a box under each held chord whose key was open when it was offered, where no leading key is shown. */
function openKeyBoxes(heard: NonNullable<Heard>, held: HeldSegment[], keys: HeldKeys): LaneBox[] {
  const stretchAt = (time: number) =>
    keys.bands
      .flatMap((band) => band.stretches)
      .find((stretch) => stretch.start <= time && time < stretch.end);
  return held.flatMap((segment) => {
    const stretch = stretchAt(segment.start);
    if (stretch && stretch.leading !== stretch.key) return [];
    const status = offeredBy(heard.listening, heard.slice, segment.start)?.keyStatus ?? null;
    const shown = stretch?.key ?? segment.reading.key;
    return openKeyBox(segment, status, shown, { kind: "held", start: segment.start, offer: null });
  });
}

/** Returns the key that competes with the key shown for a chord where the chord's key is open. */
export function rivalKey(status: KeyStatus | null, shownKey: string): string | undefined {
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

/**
 * Builds the box of the rival key under a chord whose key is open. For the reading ranked first at the end it carries
 * the mark of a label that is open to interpretation; the listener's view shows the rival without one.
 */
function openKeyBox(
  segment: HeldSegment | Segment,
  status: KeyStatus | null,
  shownKey: string,
  selection: NonNullable<LaneBox["selection"]>,
): LaneBox[] {
  const rival = rivalKey(status, shownKey);
  if (!rival) return [];
  return [
    {
      start: segment.start,
      end: segment.end,
      label: rivalKeyLabel(rival, segment.end - segment.start),
      hint: keyOpenHint(shownKey, rival),
      uncertain: selection.kind === "reading",
      texture: "hatched",
      selection,
    },
  ];
}
