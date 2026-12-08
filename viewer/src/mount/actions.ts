import { audioSink } from "../audio/noteSink";
import { type Playback, playback } from "../audio/playback";
import { clampPosition, timeOfPosition } from "../listening/playheadSteps";
import { xAtTime } from "../timeAxis";
import { centreOn, showLanes, showPlayhead } from "./drawing";
import { changingLanes } from "./selecting";
import type { Piece } from "./piece";
import { type Viewer, isAtEnd, playheadTime, positionAt } from "./viewer";

/** Moves the playhead to a position and shows what the listener held there. */
export function movePlayhead(viewer: Viewer, target: number, reveal: boolean): void {
  const { listening } = viewer.piece;
  if (!listening) return;
  const before = playheadTime(viewer);
  changingLanes(viewer, () => {
    viewer.state.position = clampPosition(listening, target);
    showLanes(viewer, Math.min(before, playheadTime(viewer)));
  });
  showPlayhead(viewer, reveal);
}

export function showFinalReading(viewer: Viewer, final: boolean): void {
  viewer.parts.transport.setFinal(final);
  viewer.parts.root.classList.toggle("shows-final", final);
  changingLanes(viewer, () => {
    viewer.state.showsFinal = final;
    showLanes(viewer);
  });
  showPlayhead(viewer, false);
}

/** Scrolls the strip so that the playhead is in the middle of it. */
export function locatePlayhead(viewer: Viewer): void {
  const { axis } = viewer.state;
  centreOn(viewer, xAtTime(axis, playheadTime(viewer)) / axis.width);
}

/** Starts or stops playing; from the end of the piece, playing starts over. */
export function togglePlaying(viewer: Viewer): void {
  if (viewer.player.isPlaying()) return viewer.player.stop();
  if (isAtEnd(viewer)) movePlayhead(viewer, 0, true);
  viewer.player.start();
}

/** Builds what plays the piece: it sounds the notes at the score's tempo and keeps the playhead with them. */
export function playerOf(piece: Piece, viewer: () => Viewer): Playback {
  return playback({
    tempo: piece.tempo,
    notes: piece.outline?.notes ?? [],
    sink: audioSink(),
    now: () => performance.now() / 1000,
    playheadTime: () => playheadTime(viewer()),
    moveTo: (time) => followMusic(viewer(), time),
    onChange: (playing) => viewer().parts.transport.setPlaying(playing),
  });
}

/**
 * Brings the playhead to the music sounding at a time.
 * Returns when the next change in the notes begins, or null at the end of the piece.
 */
function followMusic(viewer: Viewer, time: number): number | null {
  const { piece, state } = viewer;
  const position = positionAt(piece, time);
  if (position !== state.position) movePlayhead(viewer, position, true);
  if (!piece.listening || isAtEnd(viewer)) return null;
  return timeOfPosition(piece.listening, state.position + 1);
}

/** Turns the sound of playing on or off. */
export function setSound(viewer: Viewer, on: boolean): void {
  viewer.state.hasSound = on;
  viewer.parts.transport.setSound(on);
  viewer.player.setSound(on);
}
