/** What the reader has selected: a span's reading, a cadence, or a phrase ending. */
export type Selection =
  | { kind: "reading"; span: number; offer: number | null }
  | { kind: "cadence"; cadence: number }
  | { kind: "phrase"; phrase: number };

/** Writes a selection as a short key, for comparing selections and marking elements. */
export function selectionKey(selection: Selection): string {
  if (selection.kind === "reading") return `reading-${selection.span}-${selection.offer ?? "top"}`;
  if (selection.kind === "cadence") return `cadence-${selection.cadence}`;
  return `phrase-${selection.phrase}`;
}
