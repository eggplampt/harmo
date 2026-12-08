import { type Direction, neighbourSelection } from "../lanes/neighbourSelection";
import { barStep, endPosition } from "../listening/playheadSteps";
import { timeAtX } from "../timeAxis";
import { movePlayhead, togglePlaying } from "./actions";
import { type Viewer, positionAt, selectionAtPlayhead } from "./viewer";

const ARROWS: Record<string, Direction> = {
  ArrowLeft: "left",
  ArrowRight: "right",
  ArrowUp: "up",
  ArrowDown: "down",
};

const STEPS: Record<string, 1 | -1> = { ArrowLeft: -1, ArrowRight: 1, ",": -1, ".": 1 };

/** With a label selected, the arrow keys move between labels; otherwise they move the playhead. */
export function onKey(viewer: Viewer, event: KeyboardEvent): void {
  const handled = viewer.state.selection
    ? onSelectionKey(viewer, event)
    : onPlayheadKey(viewer, event);
  if (handled) event.preventDefault();
}

function onSelectionKey(viewer: Viewer, event: KeyboardEvent): boolean {
  const { lanes, selection } = viewer.state;
  const direction = ARROWS[event.key];
  if (event.key === "Escape") viewer.select(null);
  else if (direction) viewer.select(neighbourSelection(lanes, selection!, direction) ?? selection);
  else return onPlayheadKey(viewer, event);
  return true;
}

function onPlayheadKey(viewer: Viewer, event: KeyboardEvent): boolean {
  const { listening } = viewer.piece;
  const { position, selection } = viewer.state;
  const step = STEPS[event.key];
  if (event.key === "ArrowDown" || event.key === "Enter")
    viewer.select(selectionAtPlayhead(viewer) ?? selection);
  else if (!listening) return false;
  else if (step) {
    const target = event.shiftKey ? barStep(listening, position, step) : position + step;
    movePlayhead(viewer, target, true);
  } else if (event.key === "Home") movePlayhead(viewer, 0, true);
  else if (event.key === "End") movePlayhead(viewer, endPosition(listening), true);
  else if (event.key === " ") togglePlaying(viewer);
  else return false;
  return true;
}

/** Moves the playhead to the music under the pointer when the score is pressed or dragged over. */
export function onScorePointer(viewer: Viewer, event: PointerEvent): void {
  const { scoreHost } = viewer.parts.strip;
  const isDragging = scoreHost.hasPointerCapture(event.pointerId);
  if (!viewer.piece.listening || (event.type === "pointermove" && !isDragging)) return;
  if (event.type === "pointerdown") scoreHost.setPointerCapture(event.pointerId);
  const x = event.clientX - scoreHost.getBoundingClientRect().left;
  viewer.player.stop();
  movePlayhead(viewer, positionAt(viewer.piece, timeAtX(viewer.state.axis, x)), false);
}
