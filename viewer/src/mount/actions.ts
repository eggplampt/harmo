import { placeRankMarkers, showInspector } from "../inspector/inspectorView";
import { clampPosition } from "../listening/playheadSteps";
import type { Selection } from "../selection";
import { type Playback, playback } from "../view/playback";
import { markSelection, showLanes, showMapWindow, showPieceMap, showPlayhead } from "./drawing";
import { type Viewer, isAtEnd, playheadTime } from "./viewer";

/** Selects a label and opens the inspector on it, or lets go of the selection. */
export function select(viewer: Viewer, target: Selection | null): void {
  const { parts, state } = viewer;
  const hadFocus = parts.strip.scroller.contains(document.activeElement);
  state.selection = target;
  showInspector(parts.panel, viewer.context, target, () => select(viewer, null));
  placeRankMarkers(parts.panel, playheadTime(viewer));
  showPieceMap(viewer);
  markSelection(viewer, true);
  if (hadFocus && !target) parts.strip.scroller.focus({ preventScroll: true });
  showMapWindow(viewer);
}

/** Lets go of a selection that exists only at the moment the lanes are about to leave. */
function dropHeldSelection(viewer: Viewer): void {
  const kind = viewer.state.selection?.kind;
  if (kind === "held" || kind === "heldCadence") select(viewer, null);
}

/** Moves the playhead to a position and shows what the listener held there. */
export function movePlayhead(viewer: Viewer, target: number, reveal: boolean): void {
  const { listening } = viewer.piece;
  if (!listening) return;
  const before = playheadTime(viewer);
  viewer.state.position = clampPosition(listening, target);
  dropHeldSelection(viewer);
  showLanes(viewer, Math.min(before, playheadTime(viewer)));
  showPlayhead(viewer, reveal);
}

export function showFinalReading(viewer: Viewer, final: boolean): void {
  viewer.state.showsFinal = final;
  viewer.parts.transport.setFinal(final);
  viewer.parts.root.classList.toggle("shows-final", final);
  dropHeldSelection(viewer);
  showLanes(viewer);
  showPlayhead(viewer, false);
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
