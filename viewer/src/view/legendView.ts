import { el } from "../dom/element";

/**
 * Builds the line under the strip that explains the marks and the keys.
 * The entries about the reading ranked first at the end are shown only while the lanes show it.
 */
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
    el("span", "", [
      el("i", "swatch swatch-beat", "V7"),
      " the chord as it sounds at the beat, where no reading writes it so",
    ]),
    hasPlayhead
      ? el("span", "legend-final", [
          el("i", "swatch swatch-revised"),
          " heard otherwise at the time, revised later",
        ])
      : null,
    ...(hasExpert ? expertEntries() : []),
    el("span", "", keys),
  ]);
}

/** Explains the marks under the expert's labels. */
function expertEntries(): HTMLElement[] {
  const entry = (look: string, mark: string, words: string) =>
    el("span", "legend-final", [el("i", `swatch swatch-mark look-${look}`, mark), ` ${words}`]);
  return [
    entry("rewritten", "≈", "harmo's reading ranked first is the expert's, written differently"),
    entry("defensible", "~", "differs from the expert's in a way the sources leave open"),
    entry("unexplained", "≠", "differs in a way no rule accounts for"),
    entry("unexplained-offered", "≠", "the same, but another reading offered here is acceptable"),
  ];
}
