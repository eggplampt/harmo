/** A point where a time of the piece (in quarter notes) is known to lie at a horizontal position (in pixels). */
export interface Anchor {
  time: number;
  x: number;
}

/** A mapping between time and horizontal position, linear between its anchors. */
export interface TimeAxis {
  anchors: Anchor[];
  width: number;
}

/** Builds an axis on which every quarter note takes the same width. */
export function proportionalAxis(end: number, pixelsPerQuarter: number): TimeAxis {
  const width = end * pixelsPerQuarter;
  return {
    anchors: [
      { time: 0, x: 0 },
      { time: end, x: width },
    ],
    width,
  };
}

/**
 * Sorts anchors by time and drops those that would make the axis run backwards,
 * such as grace notes, which are drawn before the note they are played after.
 */
export function monotonicAnchors(anchors: Anchor[]): Anchor[] {
  const sorted = [...anchors].sort((a, b) => a.time - b.time || a.x - b.x);
  const kept: Anchor[] = [];
  for (const anchor of sorted) {
    const last = kept.at(-1);
    if (!last || (anchor.time > last.time && anchor.x > last.x)) kept.push(anchor);
  }
  return kept;
}

/** Returns the position of a time, interpolating between the anchors around it. */
export function xAtTime(axis: TimeAxis, time: number): number {
  return interpolate(axis.anchors, time, "time", "x");
}

/** Returns the time at a position, interpolating between the anchors around it. */
export function timeAtX(axis: TimeAxis, x: number): number {
  return interpolate(axis.anchors, x, "x", "time");
}

function interpolate(
  anchors: Anchor[],
  value: number,
  from: keyof Anchor,
  to: keyof Anchor,
): number {
  const first = anchors[0];
  const last = anchors.at(-1);
  if (!first || !last) return 0;
  if (value <= first[from]) return first[to];
  if (value >= last[from]) return last[to];
  const after = firstIndexAbove(anchors, value, from);
  const [low, high] = [anchors[after - 1]!, anchors[after]!];
  const share = (value - low[from]) / (high[from] - low[from]);
  return low[to] + share * (high[to] - low[to]);
}

/** Finds by bisection the first anchor whose coordinate exceeds a value. */
function firstIndexAbove(anchors: Anchor[], value: number, coordinate: keyof Anchor): number {
  let [low, high] = [0, anchors.length - 1];
  while (low < high) {
    const middle = (low + high) >> 1;
    if (anchors[middle]![coordinate] > value) high = middle;
    else low = middle + 1;
  }
  return low;
}
