/** The measure layout of the score, which `harmo view` writes beside the analysis document. */
export interface ScoreOutline {
  title: string;
  measures: OutlineMeasure[];
}

export interface OutlineMeasure {
  /** The measure number as written in the score. */
  number: string;
  /** Times and lengths are in quarter notes; times count from the start of the piece. */
  start: number;
  duration: number;
  beat_length: number;
  /** The beat on which the measure starts: 1, or later for a pickup measure. */
  first_beat: number;
}

const EPSILON = 1e-6;

/** Returns the measure sounding at a time, or undefined before the first measure. */
export function measureAt(outline: ScoreOutline, time: number): OutlineMeasure | undefined {
  return outline.measures.findLast((measure) => measure.start <= time + EPSILON);
}

/** Returns the beat of its measure on which a time falls, counting from 1. */
export function beatAt(measure: OutlineMeasure, time: number): number {
  return measure.first_beat + (time - measure.start) / measure.beat_length;
}

/** Returns the time at which the piece ends. */
export function outlineEnd(outline: ScoreOutline): number {
  const last = outline.measures.at(-1);
  return last ? last.start + last.duration : 0;
}
