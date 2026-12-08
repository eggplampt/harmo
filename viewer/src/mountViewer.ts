import type { AnalysisDocument } from "./analysisDocument";
import { catalogOf } from "./catalog";
import { el } from "./dom/element";
import type { InspectorContext } from "./inspector/inspectorContext";
import { placeRankMarkers, showInspector } from "./inspector/inspectorView";
import type { Heard } from "./lanes/heard";
import type { Lane, LaneBox } from "./lanes/lane";
import { laneContentsAt } from "./lanes/laneContentsAt";
import { type Direction, neighbourSelection } from "./lanes/neighbourSelection";
import { listeningOf, sliceAt } from "./listening/listening";
import { barStep, clampPosition, endPosition, timeOfPosition } from "./listening/playheadSteps";
import { type DrawnScore, drawScore } from "./score/drawScore";
import type { ScoreFile } from "./score/engraveScore";
import { plainPixelsPerQuarter } from "./score/scoreAnchors";
import { loadVerovio } from "./score/verovio";
import { type ScoreOutline, outlineEnd } from "./scoreOutline";
import { type Selection, selectionKey } from "./selection";
import { type TimeAxis, proportionalAxis, timeAtX, xAtTime } from "./timeAxis";
import { measureRuler } from "./view/measureRuler";
import { fillPieceMap, pieceMapView, placeMapPlayhead, placeMapWindow } from "./view/pieceMapView";
import { playback } from "./view/playback";
import {
  fillLanes,
  gutterWidth,
  placeHighlight,
  placePlayhead,
  revealRange,
  stripView,
} from "./view/stripView";
import { transportView } from "./view/transportView";
import { placeWords } from "./wording/placeWords";

/** What the viewer shows: an analysis document and, optionally, the score it analyses. */
export interface ViewerInput {
  analysis: AnalysisDocument;
  /** The measure layout of the score, for naming beats and for the ruler shown without a score. */
  outline?: ScoreOutline;
  score?: ScoreFile;
  /** The address of Verovio's script (verovio-toolkit-wasm.js). Without it the score is not drawn. */
  verovioUrl?: string;
}

export interface ViewerHandle {
  select(selection: Selection | null): void;
  /** Moves the playhead to the slice sounding at a time, in quarter notes from the start of the piece. */
  setPlayhead(time: number): void;
  /** Moves the playhead by a number of slices and returns its new position. */
  stepPlayhead(steps: number): number;
  /** Shows the final reading wherever the playhead stands, or what the listener held there. */
  showFinalReading(final: boolean): void;
  /** Resolves when the score is drawn, or has failed to draw and the plain time axis stays. */
  ready: Promise<void>;
  /** The drawn score, for tests that check the alignment of the lanes. */
  drawnScore(): DrawnScore | undefined;
  destroy(): void;
}

const ARROWS: Record<string, Direction> = {
  ArrowLeft: "left",
  ArrowRight: "right",
  ArrowUp: "up",
  ArrowDown: "down",
};

/** Builds the viewer inside a container element and returns a handle to drive it. */
export function mount(container: HTMLElement, input: ViewerInput): ViewerHandle {
  const { analysis, outline } = input;
  const end = Math.max(analysis.segments.at(-1)?.end ?? 0, outline ? outlineEnd(outline) : 0);
  const listening = listeningOf(analysis);
  const finalLanes = laneContentsAt(analysis, undefined);
  const strip = stripView();
  const notice = el("p", "notice", [], { role: "status" });
  const title = el("h1", "", outline?.title || "Harmonic analysis");
  const map = pieceMapView((share) => centreOn(share));
  const panel = el("aside", "inspector", [], { hidden: "", "aria-label": "Inspector" });
  const transport = transportView({
    onPlayPause: () => (player.isPlaying() ? player.stop() : startPlaying()),
    onFinal: (final) => showFinalReading(final),
  });
  const main = el("div", "main", [
    el("div", "strip-column", [map, strip.scroller, legend(listening !== undefined)]),
    panel,
  ]);
  const topBar = el("header", "top-bar", [title, listening ? transport.element : null, notice]);
  const root = el("div", "harmo-viewer", [topBar, main]);
  const spanDurations = analysis.segments.map((segment) => segment.end - segment.start);
  let axis: TimeAxis = proportionalAxis(end, plainPixelsPerQuarter(spanDurations));
  let lanes = finalLanes;
  let selection: Selection | null = null;
  let drawn: DrawnScore | undefined;
  let position = listening ? endPosition(listening) : 0;
  let showsFinal = false;

  const player = playback(
    () => {
      if (!listening || position >= endPosition(listening)) return null;
      movePlayhead(position + 1, true);
      const slice = listening.slices[position];
      return slice ? slice.end - slice.start : null;
    },
    (playing) => transport.setPlaying(playing),
  );

  const place = (timed: { time: number; measure: string }) =>
    placeWords(
      { time: timed.time, measure: timed.measure || measureNear(analysis, timed.time) },
      outline,
    );
  const context: InspectorContext = {
    document: analysis,
    catalog: catalogOf(analysis),
    listening,
    place,
    select: (target) => select(target),
  };

  /** Returns the point of view of the lanes: the listener at the playhead, or the final reading. */
  function heard(): Heard {
    const atEnd = !listening || position >= endPosition(listening);
    return showsFinal || atEnd ? undefined : { listening, slice: position };
  }

  function playheadTime(): number {
    return listening ? timeOfPosition(listening, position) : end;
  }

  /** Redraws everything that depends on the axis. */
  function redraw(): void {
    if (!drawn) strip.scoreHost.replaceChildren(measureRuler(outline, axis));
    fillLanes(strip, lanes, { axis, onSelect: select });
    fillPieceMap(map, finalLanes, axis);
    markSelection(false);
    showPlayhead(false);
    updateMapWindow();
  }

  /** Redraws the lanes for the point of view, flashing what replaced an earlier hearing. */
  function showLanes(flashBefore?: number): void {
    const view = heard();
    lanes = view ? laneContentsAt(analysis, view) : finalLanes;
    fillLanes(strip, lanes, { axis, onSelect: select, flashBefore });
    markSelection(false);
  }

  function showPlayhead(reveal: boolean): void {
    if (!listening) return placePlayhead(strip, null);
    const time = playheadTime();
    const line = xAtTime(axis, time);
    const view = heard();
    const unheardFrom = view ? xAtTime(axis, listening.slices[view.slice]!.end) : null;
    placePlayhead(strip, { line, unheardFrom });
    placeMapPlayhead(map, line / axis.width);
    transport.setReadout(
      position >= endPosition(listening) ? "the end" : place({ time, measure: "" }),
    );
    placeRankMarkers(panel, time);
    if (reveal) revealRange(strip, { left: line, right: unheardFrom ?? line });
  }

  function movePlayhead(target: number, reveal: boolean): void {
    if (!listening) return;
    const before = playheadTime();
    position = clampPosition(listening, target);
    if (selection?.kind === "held" || selection?.kind === "heldCadence") select(null);
    showLanes(Math.min(before, playheadTime()));
    showPlayhead(reveal);
  }

  function showFinalReading(final: boolean): void {
    showsFinal = final;
    transport.setFinal(final);
    root.classList.toggle("shows-final", final);
    if (selection?.kind === "held" || selection?.kind === "heldCadence") select(null);
    showLanes();
    showPlayhead(false);
  }

  function startPlaying(): void {
    if (listening && position >= endPosition(listening)) movePlayhead(0, true);
    player.start();
  }

  function select(target: Selection | null): void {
    const hadFocus = strip.scroller.contains(document.activeElement);
    selection = target;
    showInspector(panel, context, selection, () => select(null));
    placeRankMarkers(panel, playheadTime());
    fillPieceMap(map, finalLanes, axis);
    markSelection(true);
    if (hadFocus && !target) strip.scroller.focus({ preventScroll: true });
    updateMapWindow();
  }

  function markSelection(reveal: boolean): void {
    const key = selection && selectionKey(selection);
    const boxes = [...strip.lanesHost.querySelectorAll<HTMLElement>("[data-key]")];
    for (const box of boxes) box.classList.toggle("selected", box.dataset.key === key);
    const selected = boxes.filter((box) => box.dataset.key === key).at(-1);
    for (const box of boxes) box.tabIndex = box === (selected ?? boxes[0]) ? 0 : -1;
    const found = selection && boxOf(lanes, selection);
    const range = found
      ? { left: xAtTime(axis, found.start), right: xAtTime(axis, found.end) }
      : null;
    placeHighlight(strip, range);
    if (range && reveal) revealRange(strip, range);
    if (reveal) selected?.focus({ preventScroll: true });
  }

  function updateMapWindow(): void {
    const { scroller } = strip;
    const visible = scroller.clientWidth - gutterWidth(strip);
    placeMapWindow(map, { start: scroller.scrollLeft / axis.width, width: visible / axis.width });
  }

  function centreOn(share: number): void {
    const visible = strip.scroller.clientWidth - gutterWidth(strip);
    strip.scroller.scrollLeft = share * axis.width - visible / 2;
  }

  /** With a label selected, the arrow keys move between labels; otherwise they move the playhead. */
  function onKey(event: KeyboardEvent): void {
    const handled = selection ? onSelectionKey(event) : onPlayheadKey(event);
    if (handled) event.preventDefault();
  }

  function onSelectionKey(event: KeyboardEvent): boolean {
    const direction = ARROWS[event.key];
    if (event.key === "Escape") select(null);
    else if (direction) select(neighbourSelection(lanes, selection!, direction) ?? selection);
    else return onPlayheadKey(event);
    return true;
  }

  function onPlayheadKey(event: KeyboardEvent): boolean {
    const step = { ArrowLeft: -1, ArrowRight: 1, ",": -1, ".": 1 }[event.key] as 1 | -1 | undefined;
    if (event.key === "ArrowDown" || event.key === "Enter")
      select(selectionAtPlayhead() ?? selection);
    else if (!listening) return false;
    else if (step)
      movePlayhead(event.shiftKey ? barStep(listening, position, step) : position + step, true);
    else if (event.key === "Home") movePlayhead(0, true);
    else if (event.key === "End") movePlayhead(endPosition(listening), true);
    else if (event.key === " ") transportToggle();
    else return false;
    return true;
  }

  function transportToggle(): void {
    if (player.isPlaying()) player.stop();
    else startPlaying();
  }

  /** Returns the reading sounding at the playhead, or the last one when the playhead is at the end. */
  function selectionAtPlayhead(): Selection | undefined {
    const row = lanes.find((lane) => lane.id === "numerals")?.rows[0] ?? [];
    const time = playheadTime();
    return (row.find((box) => box.start <= time && time < box.end) ?? row.at(-1))?.selection;
  }

  function onScorePointer(event: PointerEvent): void {
    if (
      !listening ||
      (event.type === "pointermove" && !strip.scoreHost.hasPointerCapture(event.pointerId))
    )
      return;
    if (event.type === "pointerdown") strip.scoreHost.setPointerCapture(event.pointerId);
    const x = event.clientX - strip.scoreHost.getBoundingClientRect().left;
    const time = timeAtX(axis, x);
    player.stop();
    movePlayhead(time >= end ? endPosition(listening) : sliceAt(listening, time), false);
  }

  async function showScore(score: ScoreFile, verovioUrl: string): Promise<void> {
    notice.textContent = "Drawing the score…";
    root.classList.add("loading");
    try {
      const toolkit = await loadVerovio(verovioUrl);
      drawn = drawScore(strip.scoreHost, toolkit, score, { outline, end, spanDurations });
      axis = drawn.axis;
      notice.textContent = "";
    } catch (error) {
      console.warn(error);
      strip.scoreHost.replaceChildren();
      notice.textContent =
        "The score could not be drawn, so the analysis is shown on a plain time axis.";
    }
    root.classList.remove("loading");
    redraw();
  }

  const resizes = new ResizeObserver(() => {
    fillPieceMap(map, finalLanes, axis);
    updateMapWindow();
  });
  container.replaceChildren(root);
  strip.scroller.addEventListener("scroll", updateMapWindow, { passive: true });
  strip.scroller.addEventListener("keydown", onKey);
  strip.scoreHost.addEventListener("pointerdown", onScorePointer);
  strip.scoreHost.addEventListener("pointermove", onScorePointer);
  resizes.observe(strip.scroller);
  redraw();
  const canDraw = input.score && input.verovioUrl;
  if (!canDraw)
    notice.textContent = "No score to draw: the analysis is shown on a plain time axis.";
  const ready = canDraw ? showScore(input.score!, input.verovioUrl!) : Promise.resolve();

  return {
    select,
    setPlayhead: (time) =>
      listening &&
      movePlayhead(time >= end ? endPosition(listening) : sliceAt(listening, time), true),
    stepPlayhead: (steps) => {
      movePlayhead(position + steps, true);
      return position;
    },
    showFinalReading,
    ready,
    drawnScore: () => drawn,
    destroy: () => {
      player.stop();
      resizes.disconnect();
      root.remove();
    },
  };
}

function legend(hasPlayhead: boolean): HTMLElement {
  const keys = hasPlayhead
    ? "Click the score or use the arrow keys to move the playhead (Shift: by bar); Enter selects the Roman numeral there"
    : "Select a label for its rules";
  return el("p", "legend", [
    el("span", "", [
      el("i", "swatch swatch-block"),
      " readings joined in one block: open to interpretation between them",
    ]),
    el("span", "", [el("span", "q-tab q-tab-legend", "?"), " open to interpretation"]),
    el("span", "", [el("i", "swatch swatch-hatched"), " key open between two keys"]),
    hasPlayhead
      ? el("span", "", [el("i", "swatch swatch-revised"), " held at the time, revised later"])
      : null,
    el("span", "", keys),
    el("span", "", "With a label selected, the arrow keys move between labels; Esc lets go"),
  ]);
}

function boxOf(lanes: Lane[], selection: Selection): LaneBox | undefined {
  const key = selectionKey(selection);
  const boxes = lanes.flatMap((lane) => lane.rows.flat());
  return boxes.findLast((box) => box.selection && selectionKey(box.selection) === key);
}

/** Returns the number of the measure in which the span sounding at a time begins. */
function measureNear(analysis: AnalysisDocument, time: number): string {
  const slice = analysis.slices?.findLast((candidate) => candidate.start <= time);
  return (
    slice?.measure ?? analysis.segments.findLast((segment) => segment.start <= time)?.measure ?? ""
  );
}
