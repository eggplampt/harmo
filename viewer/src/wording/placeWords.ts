import { type ScoreOutline, beatAt, measureAt } from "../scoreOutline";

/** A time of the piece with the measure number the analysis document gives for it. */
export interface TimedPlace {
  time: number;
  measure: string;
}

/** Names a place the way a musician would: "m. 14, beat 3". Without an outline it names the measure alone. */
export function placeWords(place: TimedPlace, outline?: ScoreOutline): string {
  const measure = outline && measureAt(outline, place.time);
  if (!measure) return `m. ${place.measure}`;
  return `m. ${measure.number}, beat ${beatWords(beatAt(measure, place.time))}`;
}

/** Writes a beat number with at most two decimals: 3, 2.5, 1.75. */
export function beatWords(beat: number): string {
  return String(Math.round(beat * 100) / 100);
}
