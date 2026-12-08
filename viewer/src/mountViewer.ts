import type { AnalysisDocument } from "./analysisDocument";
import { catalogOf } from "./catalog";
import { el } from "./dom/element";
import type { InspectorContext } from "./inspector/inspectorContext";
import { showInspector } from "./inspector/inspectorView";
import type { Lane, LaneBox } from "./lanes/lane";
import { END_OF_PIECE, laneContentsAt } from "./lanes/laneContentsAt";
import { type Direction, neighbourSelection } from "./lanes/neighbourSelection";
import { type DrawnScore, drawScore } from "./score/drawScore";
import type { ScoreFile } from "./score/engraveScore";
import { plainPixelsPerQuarter } from "./score/scoreAnchors";
import { loadVerovio } from "./score/verovio";
import { type ScoreOutline, outlineEnd } from "./scoreOutline";
import { type Selection, selectionKey } from "./selection";
import { type TimeAxis, proportionalAxis, xAtTime } from "./timeAxis";
import { measureRuler } from "./view/measureRuler";
import { fillPieceMap, pieceMapView, placeMapWindow } from "./view/pieceMapView";
import { fillLanes, gutterWidth, placeHighlight, revealRange, stripView } from "./view/stripView";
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
  const lanes = laneContentsAt(analysis, END_OF_PIECE);
  const strip = stripView();
  const notice = el("p", "notice", [], { role: "status" });
  const title = el("h1", "", outline?.title || "Harmonic analysis");
  const map = pieceMapView((share) => centreOn(share));
  const panel = el("aside", "inspector", [], { hidden: "", "aria-label": "Inspector" });
  const main = el("div", "main", [
    el("div", "strip-column", [map, strip.scroller, legend()]),
    panel,
  ]);
  const root = el("div", "harmo-viewer", [el("header", "top-bar", [title, notice]), main]);
  const spanDurations = analysis.segments.map((segment) => segment.end - segment.start);
  let axis: TimeAxis = proportionalAxis(end, plainPixelsPerQuarter(spanDurations));
  let selection: Selection | null = null;
  let drawn: DrawnScore | undefined;

  const context: InspectorContext = {
    document: analysis,
    catalog: catalogOf(analysis),
    place: (place) =>
      placeWords(
        { time: place.time, measure: place.measure || measureNear(analysis, place.time) },
        outline,
      ),
    select: (target) => select(target),
  };

  function redraw(): void {
    if (!drawn) strip.scoreHost.replaceChildren(measureRuler(outline, axis));
    fillLanes(strip, lanes, axis, select);
    fillPieceMap(map, lanes, axis);
    markSelection(false);
    updateMapWindow();
  }

  function select(target: Selection | null): void {
    selection = target;
    showInspector(panel, context, selection, () => select(null));
    fillPieceMap(map, lanes, axis);
    markSelection(true);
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

  function onKey(event: KeyboardEvent): void {
    const direction = ARROWS[event.key];
    if (event.key === "Escape" && selection) return select(null);
    if (!direction) return;
    const target = selection
      ? neighbourSelection(lanes, selection, direction)
      : firstSelection(lanes);
    if (target) select(target);
    event.preventDefault();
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
    fillPieceMap(map, lanes, axis);
    updateMapWindow();
  });
  container.replaceChildren(root);
  strip.scroller.addEventListener("scroll", updateMapWindow, { passive: true });
  strip.scroller.addEventListener("keydown", onKey);
  resizes.observe(strip.scroller);
  redraw();
  const canDraw = input.score && input.verovioUrl;
  if (!canDraw)
    notice.textContent = "No score to draw: the analysis is shown on a plain time axis.";
  const ready = canDraw ? showScore(input.score!, input.verovioUrl!) : Promise.resolve();

  return {
    select,
    ready,
    drawnScore: () => drawn,
    destroy: () => {
      resizes.disconnect();
      root.remove();
    },
  };
}

function legend(): HTMLElement {
  return el("p", "legend", [
    el("span", "", [el("span", "q", "?"), " open to interpretation"]),
    el("span", "", [el("i", "swatch swatch-hatched"), " key open between two keys"]),
    el("span", "", [el("i", "swatch swatch-dashed"), " heard with other chord boundaries"]),
    el("span", "", "Other readings: the closest on top, fainter the further behind"),
    el("span", "", "Select a label for its rules; arrow keys move between labels"),
  ]);
}

function boxOf(lanes: Lane[], selection: Selection): LaneBox | undefined {
  const key = selectionKey(selection);
  const boxes = lanes.flatMap((lane) => lane.rows.flat());
  return boxes.findLast((box) => box.selection && selectionKey(box.selection) === key);
}

function firstSelection(lanes: Lane[]): Selection | undefined {
  return lanes.find((lane) => lane.id === "reading")?.rows[0]?.[0]?.selection;
}

/** Returns the number of the measure in which the span sounding at a time begins. */
function measureNear(analysis: AnalysisDocument, time: number): string {
  return analysis.segments.findLast((segment) => segment.start <= time)?.measure ?? "";
}
