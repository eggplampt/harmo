import { placeRankMarkers, showInspector } from "../inspector/inspectorView";
import { type Selection, selectionKey } from "../selection";
import { markSelection, showMapWindow, showPieceMap } from "./drawing";
import { type Viewer, playheadTime, selectionAtPlayhead } from "./viewer";

/** Selects a label and opens the inspector on it, or lets go of the selection. */
export function select(viewer: Viewer, target: Selection | null): void {
  const { parts, state } = viewer;
  const hadFocus = parts.root.contains(document.activeElement);
  state.selection = target;
  showInspector(parts.panel, viewer.context, target, () => select(viewer, null));
  placeRankMarkers(parts.panel, playheadTime(viewer));
  showPieceMap(viewer);
  markSelection(viewer, true);
  if (hadFocus) focusWithinLanes(viewer);
  showMapWindow(viewer);
}

/** Gives the focus to the selected label, or to the strip when the lanes do not show one. */
function focusWithinLanes({ parts }: Viewer): void {
  const selected = parts.strip.lanesHost.querySelector<HTMLElement>(".box.selected");
  (selected ?? parts.strip.scroller).focus({ preventScroll: true });
}

/**
 * Reports whether the inspector is following the playhead:
 * the selected label is the Roman numeral that the lanes show at the playhead.
 */
function isFollowing(viewer: Viewer): boolean {
  const { selection } = viewer.state;
  const atPlayhead = selectionAtPlayhead(viewer);
  return !!selection && !!atPlayhead && selectionKey(selection) === selectionKey(atPlayhead);
}

/**
 * Changes what the lanes show, and keeps the inspector and the focus with the reader:
 * an inspector that was following the playhead moves to the Roman numeral now at the playhead,
 * and a focus that was in the lanes goes to the selected label, or to the strip.
 */
export function changingLanes(viewer: Viewer, change: () => void): void {
  const { parts } = viewer;
  const follows = isFollowing(viewer);
  const hadFocus = parts.strip.lanesHost.contains(document.activeElement);
  if (!follows) dropHeldSelection(viewer);
  change();
  if (follows) followPlayhead(viewer);
  if (hadFocus) focusWithinLanes(viewer);
}

/** Moves the selection to the Roman numeral at the playhead, scrolling neither the strip nor the inspector. */
function followPlayhead(viewer: Viewer): void {
  const { parts, state } = viewer;
  const target = selectionAtPlayhead(viewer) ?? null;
  const isSame =
    target && state.selection && selectionKey(target) === selectionKey(state.selection);
  if (isSame) return;
  if (!target) return select(viewer, null);
  const scrolled = parts.panel.scrollTop;
  state.selection = target;
  showInspector(parts.panel, viewer.context, target, () => select(viewer, null));
  parts.panel.scrollTop = scrolled;
  markSelection(viewer, false);
}

/** Lets go of a selection that exists only at the moment the lanes are about to leave. */
function dropHeldSelection(viewer: Viewer): void {
  const kind = viewer.state.selection?.kind;
  const kinds = ["held", "heldCadence", "heldPhrase", "heldPivot", "heldTonicization"];
  if (kind && kinds.includes(kind)) select(viewer, null);
}
