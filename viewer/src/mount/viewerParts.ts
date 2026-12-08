import { el } from "../dom/element";
import { type KeysHelp, keysHelpView } from "../view/keysHelpView";
import { legendView } from "../view/legendView";
import { pieceMapView } from "../view/pieceMapView";
import { type Strip, stripView } from "../view/stripView";
import { type Transport, type TransportActions, transportView } from "../view/transportView";
import type { Piece } from "./piece";

/** The elements that make up the viewer. */
export interface ViewerParts {
  root: HTMLElement;
  strip: Strip;
  map: HTMLElement;
  /** The inspector's panel. */
  panel: HTMLElement;
  /** The line in the top bar that says how the score is being shown. */
  notice: HTMLElement;
  transport: Transport;
  keysHelp: KeysHelp;
}

/** What the parts ask of the viewer when the reader uses them. */
export interface PartActions extends TransportActions {
  /** Brings a place in the piece, as a share of its length, to the middle of the strip. */
  onCentre(share: number): void;
}

/** Builds the viewer's elements: the top bar, the map, the strip with its legend, the inspector, and the list of keys. */
export function viewerParts(piece: Piece, actions: PartActions): ViewerParts {
  const hasPlayhead = piece.listening !== undefined;
  const strip = stripView();
  const notice = el("p", "notice", [], { role: "status" });
  const title = el("h1", "", piece.outline?.title || "Harmonic analysis");
  const map = pieceMapView(actions.onCentre);
  const panel = el("aside", "inspector", [], { hidden: "", "aria-label": "Inspector" });
  const transport = transportView(actions);
  const column = el("div", "strip-column", [
    map,
    strip.scroller,
    legendView(hasPlayhead, piece.expertLanes.length > 0),
  ]);
  const keysHelp = keysHelpView(hasPlayhead);
  const controls = [title, hasPlayhead ? transport.element : null, notice, keysHelp.button];
  const main = el("div", "main", [column, panel]);
  // The root takes the focus when the reader clicks a part that cannot, so that the keys go on working.
  const root = el(
    "div",
    "harmo-viewer",
    [el("header", "top-bar", controls), main, keysHelp.element],
    {
      tabindex: "-1",
    },
  );
  return { root, strip, map, panel, notice, transport, keysHelp };
}
