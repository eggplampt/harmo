import { type Anchor, monotonicAnchors } from "../timeAxis";
import type { TimemapEntry } from "./verovio";

const EPSILON = 1e-6;

/**
 * Pairs each moment at which notes start with the position at which they are drawn.
 * `positionOf` gives the left edge of a drawn note or rest by its id.
 * `measureStarts` gives harmo's time for the start of each measure in written order;
 * when it matches the engraved measures, times are counted from those starts,
 * so that the two readers of the score cannot drift apart over a long piece.
 */
export function scoreAnchors(
  timemap: TimemapEntry[],
  positionOf: (id: string) => number | undefined,
  measureStarts: number[] = [],
): Anchor[] {
  const timeOf = entryTimes(timemap, measureStarts);
  const anchors = timemap.flatMap((entry, index) => {
    const x = middle(drawnPositions(entry, positionOf));
    return x === undefined ? [] : [{ time: timeOf[index]!, x }];
  });
  return monotonicAnchors(anchors);
}

/** Returns harmo's time for each timemap entry. */
export function entryTimes(timemap: TimemapEntry[], measureStarts: number[]): number[] {
  const engravedMeasures = timemap.filter((entry) => entry.measureOn).length;
  if (engravedMeasures !== measureStarts.length) return timemap.map((entry) => entry.qstamp);
  let measure = -1;
  let engravedStart = 0;
  return timemap.map((entry) => {
    if (entry.measureOn) [measure, engravedStart] = [measure + 1, entry.qstamp];
    return (measureStarts[measure] ?? 0) + entry.qstamp - engravedStart;
  });
}

/** Returns where the notes of an entry are drawn, or its rests when no note starts there. */
function drawnPositions(
  entry: TimemapEntry,
  positionOf: (id: string) => number | undefined,
): number[] {
  const positionsOf = (ids: string[] = []) => ids.flatMap((id) => positionOf(id) ?? []);
  const notes = positionsOf(entry.on);
  return notes.length > 0 ? notes : positionsOf(entry.restsOn);
}

/** Returns the median, which a note head pushed aside within a chord does not move. */
function middle(values: number[]): number | undefined {
  const sorted = [...values].sort((a, b) => a - b);
  return sorted[Math.floor((sorted.length - 1) / 2)];
}

/** Returns the width of a quarter note at which a typical span is wide enough for its label, within limits. */
export function plainPixelsPerQuarter(spanDurations: number[], needs: LabelNeed[] = []): number {
  const typical = middle(spanDurations) ?? 1;
  const wanted = TYPICAL_LABEL_WIDTH / Math.max(typical, EPSILON);
  const base = Math.min(160, Math.max(40, wanted));
  return base * wideningForLabels(needs, (start, end) => (end - start) * base);
}

/** Returns the spacing at which a typical span of the reading is wide enough for its label. */
export function spacingForLabels(
  spanDurations: number[],
  pixelsPerQuarter: number,
  spacing: number,
): number {
  const typical = middle(spanDurations) ?? 1;
  const wanted = TYPICAL_LABEL_WIDTH / Math.max(typical, EPSILON);
  return spacing * Math.max(1, wanted / pixelsPerQuarter);
}

/** Keeps a spacing within the most by which the music may be widened for its labels. */
export function limitedSpacing(spacing: number, original: number): number {
  return Math.min(spacing, original * MAX_WIDENING);
}

/** A label that should be readable in full, with the music it lies under and the width it needs in pixels. */
export interface LabelNeed {
  start: number;
  end: number;
  width: number;
}

/** Returns by how much the music must widen for every label to fit, given the width each stretch has now. */
export function wideningForLabels(
  needs: LabelNeed[],
  widthOf: (start: number, end: number) => number,
): number {
  const factors = needs.map(
    (need) => need.width / Math.max(widthOf(need.start, need.end), EPSILON),
  );
  return Math.min(MAX_WIDENING_FOR_NEEDS, Math.max(1, ...factors));
}

const TYPICAL_LABEL_WIDTH = 76;
const MAX_WIDENING = 3;

/** The most by which single labels may widen the music; past it their type shrinks and then they are cut short. */
const MAX_WIDENING_FOR_NEEDS = 1.5;
