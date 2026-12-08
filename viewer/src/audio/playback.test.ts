import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { type ScoreNote, playback } from "./playback";
import { tempoMapOf } from "./tempoMap";

/** Four quarter notes, then a half note held under two quarter notes, at 60 quarter notes a minute. */
const NOTES: ScoreNote[] = [
  [0, 1, 60],
  [1, 1, 62],
  [2, 1, 64],
  [3, 1, 65],
  [4, 2, 48],
  [4, 1, 67],
  [5, 1, 69],
];
const SLICE_STARTS = [0, 1, 2, 3, 4, 5];
const END = 6;

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

/** A piece being played, with a clock that the test moves on by hand. */
function playing(from = 0) {
  const state = { clock: 0, playhead: from, isPlaying: false };
  const played: { midi: number; delay: number; seconds: number }[] = [];
  const silenced = { times: 0 };
  const player = playback({
    tempo: tempoMapOf([{ start: 0, quarters_per_minute: 60 }]),
    notes: NOTES,
    sink: {
      play: (midi, delay, seconds) => played.push({ midi, delay, seconds }),
      silence: () => (silenced.times += 1),
    },
    now: () => state.clock,
    playheadTime: () => state.playhead,
    moveTo: (time) => {
      state.playhead = time >= END ? END : SLICE_STARTS.findLast((start) => start <= time)!;
      return time >= END ? null : (SLICE_STARTS.find((start) => start > time) ?? END);
    },
    onChange: (isPlaying) => (state.isPlaying = isPlaying),
  });
  const pass = (seconds: number) => {
    for (let step = 0; step < Math.round(seconds * 100); step += 1) {
      state.clock += 0.01;
      vi.advanceTimersByTime(10);
    }
  };
  return { player, state, played, silenced, pass };
}

test("starting sounds the note that begins at the playhead at once", () => {
  const { player, played } = playing();
  player.start();
  expect(played[0]).toMatchObject({ midi: 60, delay: 0, seconds: 1 });
});

test("the playhead follows the music at the score's tempo", () => {
  const { player, state, pass } = playing();
  player.start();
  pass(2.5);
  expect(state.playhead).toBe(2);
});

test("every note has sounded by the time its music is reached", () => {
  const { player, played, pass } = playing();
  player.start();
  pass(3.5);
  expect(played.map((note) => note.midi)).toEqual([60, 62, 64, 65]);
});

test("at half speed the music takes twice as long", () => {
  const { player, state, pass } = playing();
  player.setSpeed(0.5);
  player.start();
  pass(2.5);
  expect(state.playhead).toBe(1);
});

test("at half speed a note sounds for twice as long", () => {
  const { player, played } = playing();
  player.setSpeed(0.5);
  player.start();
  expect(played[0]?.seconds).toBe(2);
});

test("starting within a held note sounds the rest of it", () => {
  const { player, played } = playing(5);
  player.start();
  expect(played).toContainEqual({ midi: 48, delay: 0, seconds: 1 });
});

test("without sound the playhead moves and no note sounds", () => {
  const { player, played, state, pass } = playing();
  player.setSound(false);
  player.start();
  pass(1.5);
  expect([played.length, state.playhead]).toEqual([0, 1]);
});

test("playing ends when the piece is over", () => {
  const { player, state, pass } = playing(4);
  player.start();
  pass(2.2);
  expect([state.isPlaying, state.playhead, player.isPlaying()]).toEqual([false, END, false]);
});

test("stopping silences the notes still sounding", () => {
  const { player, silenced } = playing();
  player.start();
  player.stop();
  expect(silenced.times).toBe(1);
});

test("the notes sounded are counted", () => {
  const { player, pass } = playing();
  player.start();
  pass(1.5);
  expect(player.soundedNotes()).toBe(2);
});
