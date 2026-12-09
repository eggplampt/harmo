import type { Reading } from "./analysisDocument";

/**
 * The expert analyses of a piece of the corpus, compared with the reading ranked first at the end as the bench compares them.
 * `harmo view --expert` writes it. Times are in quarter notes from the start of the piece.
 */
export interface ExpertDocument {
  /** The corpus piece whose analyses these are. */
  piece: string;
  /** The main analysis first. */
  analysts: Analyst[];
  /** The piece's labeled cadences or phrase endings, if it has any. */
  cadences: ExpertCadences | null;
}

export interface Analyst {
  /** "main" for the corpus's primary analysis, otherwise the analyst's name. */
  name: string;
  labels: ExpertLabel[];
  /** The stretches of the analyst's labels that turn toward another key within the key around them. */
  tonicizations?: ExpertTonicization[];
  differences: Difference[];
}

/** A stretch of an analyst's labels that tonicizes one key within another. */
export interface ExpertTonicization {
  start: number;
  end: number;
  home: string;
  key: string;
  /** The Roman numeral of the tonicized key's tonic triad in the key around it, such as "V". */
  degree: string;
  /** True when the analyst writes the stretch in the tonicized key, false for applied chords such as V7/V. */
  is_key_area: boolean;
}

/** An analyst's label over a stretch of music. */
export interface ExpertLabel {
  start: number;
  end: number;
  reading: Reading;
}

/** A stretch in which the bench's `full` measure counts the reading ranked first at the end wrong against an analyst. */
export interface Difference {
  start: number;
  end: number;
  /** The equivalence by which `full eq` counts the reading ranked first at the end right all the same, if one does. */
  credit: string | null;
  /** True when the analyst's label is among the alternatives of the reading ranked first at the end, as `offered` counts it. */
  offered: boolean;
  /** True when the reading ranked first at the end is in another key than the analyst's label. */
  key_differs: boolean;
}

export interface ExpertCadences {
  /** True when the labels are phrase endings, which are compared with the first-ranked reading's phrase endings. */
  are_phrase_endings: boolean;
  labels: ExpertCadence[];
}

/** A labeled cadence or phrase ending. */
export interface ExpertCadence {
  time: number;
  /** The cadence's type, such as "PAC", or null for a phrase ending. */
  kind: string | null;
  key: string | null;
  /** True when the reading ranked first at the end has a cadence, or for a phrase ending an ending, within a quarter note. */
  is_found: boolean;
  /** The type of the first-ranked reading's cadence there, for a labeled cadence that is found. */
  engine_kind: string | null;
}
