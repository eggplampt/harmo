import { clampPosition } from "../listening/playheadSteps";
import { xAtTime } from "../timeAxis";
import { type Playback, playback } from "../view/playback";
import { centreOn, showLanes, showPlayhead } from "./drawing";
import { changingLanes } from "./selecting";
import { type Viewer, isAtEnd, playheadTime } from "./viewer";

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

/** Builds what moves the playhead on by one slice at a time, each for as long as it sounds. */
export function playerOf(viewer: () => Viewer): Playback {
  const advance = () => {
    const { piece, state } = viewer();
    if (isAtEnd(viewer())) return null;
    movePlayhead(viewer(), state.position + 1, true);
    const slice = piece.listening?.slices[state.position];
    return slice ? slice.end - slice.start : null;
  };
  return playback(advance, (playing) => viewer().parts.transport.setPlaying(playing));
}
