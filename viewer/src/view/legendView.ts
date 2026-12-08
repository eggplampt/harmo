import { el } from "../dom/element";

/** Builds the line under the strip that explains the marks and the keys. */
export function legendView(hasPlayhead: boolean): HTMLElement {
  const keys = hasPlayhead
    ? "Click the score or press ← → to move the playhead; Enter inspects the Roman numeral there; ? lists all keys"
    : "Select a label for its rules; ? lists the keys";
  return el("p", "legend", [
    el("span", "", [
      el("i", "swatch swatch-block"),
      " chords or readings joined in one block: open to interpretation between them",
    ]),
    el("span", "", [el("span", "q-tab q-tab-legend", "?"), " open to interpretation"]),
    el("span", "", [el("i", "swatch swatch-hatched"), " key open between two keys"]),
    hasPlayhead
      ? el("span", "", [el("i", "swatch swatch-revised"), " held at the time, revised later"])
      : null,
    el("span", "", keys),
  ]);
}
