import type { Reading } from "./analysisDocument";

/**
 * The expert analyses of a piece of the corpus, compared with the readings harmo offers as the bench compares them.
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
 * A stretch in which none of the readings offered two bars on is an analyst's label, judged by the best of the bench's
 * practical verdicts on those readings against that analyst.
 */
export interface Difference {
  start: number;
  end: number;
  /** The verdict on the best reading offered. */
  verdict: Verdict;
  /**
   * Why the reading gets its verdict: the name of the equivalence for a label written differently, otherwise the
   * rule that makes it defensible or what differs in an unexplained label.
   */
  reason: string;
  /** The first of the readings offered with the best verdict, or null where no reading is offered. */
  offered: BestOffered | null;
}

/** The reading offered at a moment that comes closest to an analyst's label. */
export interface BestOffered {
  reading: Reading;
  /** Its place in the order of the readings offered, 0 for the reading ranked first. */
  rank: number;
}

export interface ExpertCadences {
  /** True when the labels are phrase endings, which name no cadence type. */
  are_phrase_endings: boolean;
  labels: ExpertCadence[];
}

/** A labeled cadence or phrase ending. */
export interface ExpertCadence {
  time: number;
  /** The cadence's type, such as "PAC", or null for a phrase ending. */
  kind: string | null;
  key: string | null;
  /**
   * True when a reading offered two bars on, at a moment within a quarter note, hears a cadence of the label's type
   * there, or for a phrase ending, ends a phrase there.
   */
  is_found: boolean;
  /**
   * For a labeled cadence, the type harmo offers near it: the label's own where it is found, otherwise the type heard by
   * the highest-ranked reading at the nearest moment with a cadence, or null where none is near.
   */
  engine_kind: string | null;
  /** True when that cadence, or for a phrase ending that ending, is heard by the reading ranked first at its moment. */
  is_ranked_first: boolean;
}
