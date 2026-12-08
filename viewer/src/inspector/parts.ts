import { el } from "../dom/element";

/** Builds a titled section of the inspector. */
export function section(
  title: string,
  children: (Node | string | null | false)[],
  note?: string,
): HTMLElement {
  return el("section", "insp-section", [
    el("h3", "", title),
    note ? el("p", "insp-note", note) : null,
    ...children,
  ]);
}

/** Builds a bar that grows right for a positive share and left for a negative one. */
export function divergingBar(share: number): HTMLElement {
  const side = share >= 0 ? "pos" : "neg";
  const fill = el("i", side, [], {
    style: `width:${Math.min(50, Math.abs(share) * 50).toFixed(1)}%`,
  });
  return el("span", "bar", [fill], { "aria-hidden": "true" });
}

/** Writes a number with its sign, using a true minus sign. */
export function signed(value: number, digits = 2): string {
  const text = Math.abs(value).toFixed(digits);
  return value < 0 ? `−${text}` : `+${text}`;
}
