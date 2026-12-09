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

/** A verdict on a label that is not the expert's, from the bench's four verdicts. */
export type Verdict = "written differently" | "defensible" | "unexplained";

/**
 * A stretch in which the reading ranked first at the end is not an analyst's label, judged by the bench's practical
 * verdicts against that analyst.
 */
export interface Difference {
  start: number;
  end: number;
  verdict: Verdict;
  /**
   * Why the reading gets its verdict: the name of the equivalence for a label written differently, otherwise the
   * rule that makes it defensible or what differs in an unexplained label.
   */
  reason: string;
  /** True when a reading offered at the moment is right, written differently or defensible against the analyst. */
  acceptable_offered: boolean;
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
