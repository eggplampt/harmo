import type { Listening } from "../listening/listening";

/**
 * The point of view of the lanes: what the listener held after a slice,
 * or undefined for the reading ranked first at the end of the whole piece.
 */
export type Heard = { listening: Listening; slice: number } | undefined;

/** Returns the time up to which the listener has heard the piece. */
export function heardUntil(heard: Heard): number {
  return heard ? heard.listening.slices[heard.slice]!.end : Infinity;
}
