/** The pace of playback, in quarter notes a second. */
const QUARTERS_PER_SECOND = 2;

/** Steps through the piece at a steady pace, without sound. */
export interface Playback {
  isPlaying(): boolean;
  start(): void;
  stop(): void;
}

/**
 * Builds a playback that calls `advance` to move one step on.
 * `advance` returns the length of the step just begun in quarter notes, or null at the end of the piece.
 */
export function playback(
  advance: () => number | null,
  onChange: (playing: boolean) => void,
): Playback {
  let timer: ReturnType<typeof setTimeout> | undefined;
  const stop = () => {
    clearTimeout(timer);
    timer = undefined;
    onChange(false);
  };
  const step = () => {
    const quarters = advance();
    if (quarters === null) return stop();
    timer = setTimeout(step, (quarters / QUARTERS_PER_SECOND) * 1000);
  };
  return {
    isPlaying: () => timer !== undefined,
    start: () => {
      onChange(true);
      timer = setTimeout(step, 0);
    },
    stop,
  };
}
