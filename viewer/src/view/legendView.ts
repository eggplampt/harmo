import { el } from "../dom/element";

/** Builds the line under the strip that explains the marks and the keys. */
export function legendView(hasPlayhead: boolean, hasExpert = false): HTMLElement {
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
    el("span", "", [
      el("i", "swatch swatch-nested", "→ V"),
      " a brief turn toward another key (a tonicization), inside the key around it",
    ]),
    hasPlayhead
      ? el("span", "", [el("i", "swatch swatch-revised"), " heard at the time, revised later"])
      : null,
    ...(hasExpert ? expertEntries() : []),
    el("span", "", keys),
  ]);
}

/** Explains the marks under the expert's labels. */
function expertEntries(): HTMLElement[] {
  const entry = (look: string, mark: string, words: string) =>
    el("span", "", [el("i", `swatch swatch-mark look-${look}`, mark), ` ${words}`]);
  return [
    entry("differs", "≠", "harmo's final reading differs from the expert's"),
    entry("alternative", "≠", "differs, but the expert's reading is among harmo's alternatives"),
    entry("equivalent", "≈", "differs only in notation"),
  ];
}
