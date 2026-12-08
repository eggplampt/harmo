/** What the reader has selected: a span's reading, a cadence, or a phrase ending. */
export type Selection =
  | { kind: "reading"; span: number; offer: number | null }
  | { kind: "cadence"; cadence: number }
  | { kind: "phrase"; phrase: number }
  /** A segment that the listener held after a slice and the final reading does not keep. */
  | { kind: "held"; moment: number; index: number }
  /** A cadence of `cadences.held` that the final reading does not keep. */
  | { kind: "heldCadence"; cadence: number }
  /** A phrase ending of `phrases.held` that the final reading does not keep. */
  | { kind: "heldPhrase"; phrase: number };

/** Writes a selection as a short key, for comparing selections and marking elements. */
export function selectionKey(selection: Selection): string {
  if (selection.kind === "reading") return `reading-${selection.span}-${selection.offer ?? "top"}`;
  if (selection.kind === "cadence") return `cadence-${selection.cadence}`;
  if (selection.kind === "phrase") return `phrase-${selection.phrase}`;
  if (selection.kind === "held") return `held-${selection.moment}-${selection.index}`;
  if (selection.kind === "heldPhrase") return `held-phrase-${selection.phrase}`;
  return `held-cadence-${selection.cadence}`;
}
