import type { NoteSink } from "./noteSink";
import { type TempoMap, quartersAt, secondsAt } from "./tempoMap";

/** A note of the score: its onset and duration in quarter notes, and its MIDI pitch. */
export type ScoreNote = [onset: number, duration: number, midi: number];

/** Plays the score from the playhead: it sounds the notes and moves the playhead with them. */
export interface Playback {
  isPlaying(): boolean;
  start(): void;
  stop(): void;
  /** Turns the sound on or off. Without sound the playhead moves at the same pace. */
  setSound(on: boolean): void;
  /** Sets the pace as a share of the score's tempo: 1 for the tempo as written. */
  setSpeed(speed: number): void;
  /** The number of notes sounded so far, for tests. */
  soundedNotes(): number;
}

/** What playing needs from the viewer and the browser. */
export interface PlaybackParts {
  tempo: TempoMap;
  /** The notes of the score in order of onset. */
  notes: ScoreNote[];
  /** Sounds the notes; undefined where the browser cannot. */
  sink?: NoteSink;
  /** Returns the time in seconds of a clock that never runs backwards. */
  now(): number;
  /** Returns the time of the score at which the playhead stands. */
  playheadTime(): number;
  /**
   * Moves the playhead to the music sounding at a time of the score.
   * Returns the time at which the next change in the notes begins, or null when the piece is over.
   */
  moveTo(time: number): number | null;
  onChange(playing: boolean): void;
}

/** How far ahead of the clock notes are handed to the sink, and the longest and shortest wait between two looks, in seconds. */
const SCHEDULE_AHEAD = 0.3;
const LONGEST_WAIT = 0.1;
const SHORTEST_WAIT = 0.004;

/** Where playing began: a time of the score, the clock's time then, and the pace. */
interface Origin {
  quarters: number;
  clock: number;
  speed: number;
}

export function playback(parts: PlaybackParts): Playback {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let origin: Origin | undefined;
  let speed = 1;
  let hasSound = true;
  let nextNote = 0;
  let sounded = 0;

  const secondsSince = (from: Origin) => (parts.now() - from.clock) * from.speed;
  const quartersNow = (from: Origin) =>
    quartersAt(parts.tempo, secondsAt(parts.tempo, from.quarters) + secondsSince(from));
  /** Returns how long from now a time of the score is reached, in seconds. */
  const delayUntil = (from: Origin, quarters: number) =>
    (secondsAt(parts.tempo, quarters) -
      secondsAt(parts.tempo, from.quarters) -
      secondsSince(from)) /
    from.speed;

  const sound = (from: Origin, [onset, duration, midi]: ScoreNote, begins: number) => {
    const seconds = delayUntil(from, onset + duration) - delayUntil(from, begins);
    parts.sink?.play(midi, Math.max(0, delayUntil(from, begins)), seconds);
    sounded += 1;
  };
  /** Hands the sink the notes that begin within the next stretch of time. */
  const scheduleNotes = (from: Origin) => {
    while (nextNote < parts.notes.length) {
      const note = parts.notes[nextNote]!;
      if (delayUntil(from, note[0]) > SCHEDULE_AHEAD) break;
      if (hasSound) sound(from, note, note[0]);
      nextNote += 1;
    }
  };
  /** Sounds the notes that began before a time of the score and are still held then, from that time on. */
  const soundHeldNotes = (from: Origin) => {
    const held = parts.notes.filter(
      ([onset, duration]) => onset < from.quarters && onset + duration > from.quarters + 1e-6,
    );
    if (hasSound) for (const note of held) sound(from, note, from.quarters);
  };
  const begin = (quarters: number) => {
    origin = { quarters, clock: parts.now(), speed };
    nextNote = parts.notes.findIndex(([onset]) => onset >= quarters - 1e-6);
    if (nextNote < 0) nextNote = parts.notes.length;
    soundHeldNotes(origin);
  };
  const stop = () => {
    clearTimeout(timer);
    timer = undefined;
    origin = undefined;
    parts.sink?.silence();
    parts.onChange(false);
  };
  const tick = () => {
    if (!origin) return;
    const next = parts.moveTo(quartersNow(origin));
    if (next === null || !origin) return stop();
    scheduleNotes(origin);
    const wait = Math.min(LONGEST_WAIT, Math.max(SHORTEST_WAIT, delayUntil(origin, next)));
    timer = setTimeout(tick, wait * 1000);
  };
  /** Begins again from the music sounding now, as after a change of pace or of sound. */
  const resume = () => {
    if (!origin) return;
    parts.sink?.silence();
    begin(quartersNow(origin));
  };
  return {
    isPlaying: () => origin !== undefined,
    start: () => {
      begin(parts.playheadTime());
      parts.onChange(true);
      tick();
    },
    stop,
    setSound: (on) => {
      hasSound = on;
      resume();
    },
    setSpeed: (value) => {
      speed = value;
      resume();
    },
    soundedNotes: () => sounded,
  };
}
