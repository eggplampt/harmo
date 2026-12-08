import type { Listening } from "./listening";

/**
 * The places where the playhead can stand: the start of each slice, by its index,
 * and the end of the piece, whose position is the number of slices.
 */
export function endPosition(listening: Listening): number {
  return listening.slices.length;
}

/** Returns the time of a playhead position. */
export function timeOfPosition(listening: Listening, position: number): number {
  const slice = listening.slices[position];
  return slice ? slice.start : (listening.slices.at(-1)?.end ?? 0);
}

/** Keeps a position within the piece. */
export function clampPosition(listening: Listening, position: number): number {
  return Math.max(0, Math.min(endPosition(listening), position));
}

/** Returns the position a bar further on (direction 1) or back (direction -1): the nearest start of a measure. */
export function barStep(listening: Listening, position: number, direction: 1 | -1): number {
  const { slices } = listening;
  const startsBar = (index: number) =>
    index === 0 || slices[index]!.measure !== slices[index - 1]!.measure;
  let next = position + direction;
  while (next > 0 && next < slices.length && !startsBar(next)) next += direction;
  return clampPosition(listening, next);
}

/** Returns, of the given stops, the nearest one beyond a position in a direction, if there is one. */
export function nearestStop<Stop extends { position: number }>(
  stops: Stop[],
  position: number,
  direction: 1 | -1,
): Stop | undefined {
  const ahead = (stop: Stop) => (stop.position - position) * direction;
  return stops
    .filter((stop) => ahead(stop) > 0)
    .reduce<Stop | undefined>(
      (nearest, stop) => (nearest && ahead(nearest) <= ahead(stop) ? nearest : stop),
      undefined,
    );
}
