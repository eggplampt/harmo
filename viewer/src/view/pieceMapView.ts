import { el } from "../dom/element";
import type { Lane, LaneBox } from "../lanes/lane";
import { type TimeAxis, xAtTime } from "../timeAxis";

/** The narrowest stretch of the map, in pixels, in which a label is written. */
const LABEL_ROOM = 64;

/** The part of the piece in view, as shares of the strip's width. */
export interface MapWindow {
  start: number;
  width: number;
}

/**
 * Fills the map of the whole piece: key areas with the tonicizations inside them and open stretches hatched,
 * cadences, phrase endings.
 * Positions are shares of the strip's width, so the window over the part in view keeps its size while scrolling.
 */
export function fillPieceMap(map: HTMLElement, lanes: Lane[], axis: TimeAxis): void {
  const share = (time: number) => (xAtTime(axis, time) / axis.width) * 100;
  const rows = (id: string) => lanes.find((lane) => lane.id === id)?.rows ?? [];
  const [areas = [], nested = [], open = []] = rows("key");
  const room = (box: LaneBox) => ((share(box.end) - share(box.start)) / 100) * map.clientWidth;
  const stretch = (box: LaneBox, className: string, labelled: boolean) =>
    el("div", className, labelled && room(box) > LABEL_ROOM ? box.label : "", {
      style: `left:${share(box.start)}%;width:${share(box.end) - share(box.start)}%`,
      title: box.hint,
    });
  const marked = (id: string) =>
    rows(id)
      .flat()
      .filter((box) => box.mark !== undefined);
  const cadences = marked("cadences").sort((a, b) => a.start - b.start);
  const markers = cadences.map((box, index) => {
    const next = cadences[index + 1];
    const space = next
      ? ((share(next.mark!) - share(box.mark!)) / 100) * map.clientWidth
      : Infinity;
    const label = el("span", "map-cadence-label", box.label);
    const className = box.uncertain ? "map-cadence uncertain" : "map-cadence";
    return el("div", className, [el("i"), space > LABEL_ROOM + 16 ? label : null], {
      style: `left:${share(box.mark!)}%`,
      title: box.hint,
    });
  });
  const ticks = marked("phrases").map((box) =>
    el("i", "map-phrase", [], { style: `left:${share(box.mark!)}%`, title: box.hint }),
  );
  map
    .querySelector(".map-content")!
    .replaceChildren(
      el("div", "map-keys", [
        ...areas.map((box) => stretch(box, "map-key", true)),
        ...nested.map((box) => stretch(box, "map-nested", false)),
        ...open.map((box) => stretch(box, "map-open", false)),
      ]),
      el("div", "map-cadences", markers),
      el("div", "map-phrases", ticks),
    );
}

/** Builds the empty map with the window that shows which part of the piece is in view. */
export function pieceMapView(onMove: (share: number) => void): HTMLElement {
  const viewport = el("div", "map-window", [], {
    title: "The part of the piece in view. Drag to move.",
  });
  const playhead = el("i", "map-playhead", [], { hidden: "" });
  const track = el("div", "map-track", [el("div", "map-content"), playhead, viewport]);
  const moveTo = (event: PointerEvent) => {
    const bounds = track.getBoundingClientRect();
    onMove((event.clientX - bounds.left) / bounds.width);
  };
  track.addEventListener("pointerdown", (event) => {
    track.setPointerCapture(event.pointerId);
    moveTo(event);
  });
  track.addEventListener("pointermove", (event) => {
    if (track.hasPointerCapture(event.pointerId)) moveTo(event);
  });
  return el("div", "map", [el("div", "lane-name", "Whole piece"), track]);
}

/** Moves the map's window to the part of the piece in view. */
export function placeMapWindow(map: HTMLElement, window: MapWindow): void {
  const viewport = map.querySelector<HTMLElement>(".map-window")!;
  viewport.style.left = `${window.start * 100}%`;
  viewport.style.width = `${Math.min(1, window.width) * 100}%`;
}

/** Shows the playhead on the map at a share of the strip's width. */
export function placeMapPlayhead(map: HTMLElement, share: number): void {
  const playhead = map.querySelector<HTMLElement>(".map-playhead")!;
  playhead.hidden = false;
  playhead.style.left = `${share * 100}%`;
}
