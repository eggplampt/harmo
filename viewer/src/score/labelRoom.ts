import type { TimeAxis } from "../timeAxis";

/** A label that should be readable in full, with the music it lies under and the width it needs in pixels. */
export interface LabelNeed {
  start: number;
  end: number;
  width: number;
}

/** The room that the labels beginning at one time need before the next labels begin, in pixels. */
export interface LabelRoom {
  time: number;
  width: number;
}

/** Returns, for each time at which labels begin, the room that the widest of them needs, in time order. */
export function widestRooms(needs: LabelNeed[]): LabelRoom[] {
  const widest = new Map<number, number>();
  for (const need of needs)
    widest.set(need.start, Math.max(widest.get(need.start) ?? 0, need.width));
  return [...widest].map(([time, width]) => ({ time, width })).sort((a, b) => a.time - b.time);
}

/**
 * Builds an axis on which a quarter note takes a given width,
 * and the music from one label's beginning to the next is widened wherever the label needs more.
 */
export function roomyAxis(end: number, pixelsPerQuarter: number, rooms: LabelRoom[]): TimeAxis {
  const within = rooms.filter((room) => room.time > 0 && room.time < end);
  const roomAtStart = rooms.find((room) => room.time === 0)?.width ?? 0;
  const stretches = [{ time: 0, width: roomAtStart }, ...within];
  const anchors = [{ time: 0, x: 0 }];
  stretches.forEach((stretch, index) => {
    const until = stretches[index + 1]?.time ?? end;
    const natural = (until - stretch.time) * pixelsPerQuarter;
    anchors.push({ time: until, x: anchors.at(-1)!.x + Math.max(natural, stretch.width) });
  });
  return { anchors, width: anchors.at(-1)!.x };
}
