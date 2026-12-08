import { el } from "../dom/element";

/** Builds the line under the strip that explains the marks and the keys. */
export function legendView(hasPlayhead: boolean): HTMLElement {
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
