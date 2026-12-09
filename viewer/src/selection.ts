/**
 * What the reader has selected. A selection belongs to one point of view:
 * the reading ranked first at the end of the whole piece, or what the listener holds at the playhead,
 * except for what another offered reading hears, which both points of view show.
 */
export type Selection = FinalSelection | HeldSelection | OfferedSelection;

/** A label of the reading ranked first at the end. */
export type FinalSelection =
  | { kind: "reading"; span: number; offer: number | null }
  /** The figure heard at the beat among the chords offered for a span of the reading ranked first at the end. */
  | { kind: "beat"; span: number; chord: number }
  | { kind: "cadence"; cadence: number }
  | { kind: "phrase"; phrase: number }
  /** The pivot chord of a key change of the reading ranked first at the end. */
  | { kind: "pivot"; change: number }
  /** A tonicization of the reading ranked first at the end: a stretch that turns toward another key within the key around it. */
  | { kind: "tonicization"; tonicization: number };

/** A label of what the listener holds at the playhead. It names nothing of the reading ranked first at the end. */
export type HeldSelection =
  /** The chord that the reading held begins at a time, or a reading offered there. */
  | { kind: "held"; start: number; offer: number | null }
  /** The figure heard at the beat among the chords offered where a held chord begins. */
  | { kind: "heldBeat"; start: number; chord: number }
  /** The committed key over the stretch that begins at a slice. */
  | { kind: "heldKey"; slice: number }
  /** A pivot chord of `key_changes.held`. */
  | { kind: "heldPivot"; change: number }
  /** A tonicization of `tonicizations.held`. */
  | { kind: "heldTonicization"; tonicization: number }
  /** A cadence of `cadences.held`. */
  | { kind: "heldCadence"; cadence: number }
  /** A phrase ending of `phrases.held`. */
  | { kind: "heldPhrase"; phrase: number };

/** Something that a reading offered where it arrives or begins hears, by its place in the document's `offered` list. */
export type OfferedSelection =
  | { kind: "offeredCadence"; mark: number }
  | { kind: "offeredPhrase"; mark: number }
  | { kind: "offeredKeyChange"; mark: number }
  | { kind: "offeredTonicization"; mark: number };

const OFFERED_KINDS = [
  "offeredCadence",
  "offeredPhrase",
  "offeredKeyChange",
  "offeredTonicization",
];

/** Reports whether a selection is something that another offered reading hears. */
export function isOfferedSelection(selection: Selection): selection is OfferedSelection {
  return OFFERED_KINDS.includes(selection.kind);
}

const HELD_KINDS = [
  "held",
  "heldBeat",
  "heldKey",
  "heldPivot",
  "heldTonicization",
  "heldCadence",
  "heldPhrase",
];

/** Reports whether a selection is a label of what the listener holds at the playhead. */
export function isHeldSelection(selection: Selection): selection is HeldSelection {
  return HELD_KINDS.includes(selection.kind);
}

/** Writes a selection as a short key, for comparing selections and marking elements. */
export function selectionKey(selection: Selection): string {
  if (isOfferedSelection(selection)) return `${offeredKeyPrefix(selection)}-${selection.mark}`;
  if (selection.kind === "reading") return `reading-${selection.span}-${selection.offer ?? "top"}`;
  if (selection.kind === "beat") return `beat-${selection.span}-${selection.chord}`;
  if (selection.kind === "cadence") return `cadence-${selection.cadence}`;
  if (selection.kind === "phrase") return `phrase-${selection.phrase}`;
  if (selection.kind === "pivot") return `pivot-${selection.change}`;
  if (selection.kind === "tonicization") return `tonicization-${selection.tonicization}`;
  if (selection.kind === "held") return `held-${selection.start}-${selection.offer ?? "top"}`;
  if (selection.kind === "heldBeat") return `held-beat-${selection.start}-${selection.chord}`;
  if (selection.kind === "heldKey") return `held-key-${selection.slice}`;
  if (selection.kind === "heldPivot") return `held-pivot-${selection.change}`;
  if (selection.kind === "heldTonicization") return `held-tonicization-${selection.tonicization}`;
  if (selection.kind === "heldPhrase") return `held-phrase-${selection.phrase}`;
  return `held-cadence-${selection.cadence}`;
}

function offeredKeyPrefix(selection: OfferedSelection): string {
  if (selection.kind === "offeredCadence") return "offered-cadence";
  if (selection.kind === "offeredPhrase") return "offered-phrase";
  if (selection.kind === "offeredKeyChange") return "offered-key-change";
  return "offered-tonicization";
}
