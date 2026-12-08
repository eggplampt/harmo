/** A tempo of the score and the time from which it is in force, in quarter notes from the start of the piece. */
export interface Tempo {
  start: number;
  quarters_per_minute: number;
}

/** The tempo at which a score that gives none is played, in quarter notes a minute. */
export const DEFAULT_TEMPO = 90;

/** A stretch of the piece at one tempo, with the time in seconds at which it begins when the piece is played from its start. */
interface Stretch {
  start: number;
  seconds: number;
  quartersPerSecond: number;
}

/** A mapping between time in the score, in quarter notes, and time in a performance at the score's tempos, in seconds. */
export interface TempoMap {
  stretches: Stretch[];
}

/**
 * Builds the tempo map of a score. The first tempo also holds for the music before it,
 * and a score without tempos is played at the default tempo.
 */
export function tempoMapOf(tempos: Tempo[]): TempoMap {
  const usable = tempos.filter((tempo) => tempo.quarters_per_minute > 0);
  const marks = usable.length > 0 ? usable : [{ start: 0, quarters_per_minute: DEFAULT_TEMPO }];
  const stretches: Stretch[] = [];
  marks.forEach((mark, index) => {
    const start = index === 0 ? 0 : mark.start;
    const before = stretches.at(-1);
    const seconds = before ? before.seconds + (start - before.start) / before.quartersPerSecond : 0;
    stretches.push({ start, seconds, quartersPerSecond: mark.quarters_per_minute / 60 });
  });
  return { stretches };
}

/** Returns the time in seconds at which a time of the score is reached. */
export function secondsAt(map: TempoMap, quarters: number): number {
  const stretch = map.stretches.findLast((each) => each.start <= quarters) ?? map.stretches[0]!;
  return stretch.seconds + (quarters - stretch.start) / stretch.quartersPerSecond;
}

/** Returns the time of the score, in quarter notes, that is reached after a number of seconds. */
export function quartersAt(map: TempoMap, seconds: number): number {
  const stretch = map.stretches.findLast((each) => each.seconds <= seconds) ?? map.stretches[0]!;
  return stretch.start + (seconds - stretch.seconds) * stretch.quartersPerSecond;
}

/** Returns the tempo in force at a time of the score, in quarter notes a minute. */
export function tempoAt(map: TempoMap, quarters: number): number {
  const stretch = map.stretches.findLast((each) => each.start <= quarters) ?? map.stretches[0]!;
  return stretch.quartersPerSecond * 60;
}
