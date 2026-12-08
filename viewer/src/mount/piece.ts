import type { AnalysisDocument } from "../analysisDocument";
import { blockLabelNeeds } from "../lanes/labelNeeds";
import type { Lane } from "../lanes/lane";
import { laneContentsAt } from "../lanes/laneContentsAt";
import { type Listening, listeningOf } from "../listening/listening";
import type { LabelNeed } from "../score/scoreAnchors";
import { type ScoreOutline, outlineEnd } from "../scoreOutline";
import type { ViewerInput } from "../viewerInput";
import { placeWords } from "../wording/placeWords";

/** What the viewer knows about the piece from the start, and never changes. */
export interface Piece {
  analysis: AnalysisDocument;
  outline?: ScoreOutline;
  /** The time at which the piece ends, in quarter notes from its start. */
  end: number;
  /** What the listener held as the piece went on, when the document tells it. */
  listening?: Listening;
  /** The lanes of the final reading. */
  finalLanes: Lane[];
  spanDurations: number[];
  labelNeeds: LabelNeed[];
}

export function pieceOf({ analysis, outline }: ViewerInput): Piece {
  const finalLanes = laneContentsAt(analysis, undefined);
  return {
    analysis,
    outline,
    end: Math.max(analysis.segments.at(-1)?.end ?? 0, outline ? outlineEnd(outline) : 0),
    listening: listeningOf(analysis),
    finalLanes,
    spanDurations: analysis.segments.map((segment) => segment.end - segment.start),
    labelNeeds: blockLabelNeeds(finalLanes),
  };
}

/** Names a time in the piece by measure and beat. */
export function placeIn(piece: Piece, timed: { time: number; measure: string }): string {
  const measure = timed.measure || measureNear(piece.analysis, timed.time);
  return placeWords({ time: timed.time, measure }, piece.outline);
}

/** Returns the number of the measure in which the span sounding at a time begins. */
function measureNear(analysis: AnalysisDocument, time: number): string {
  const slice = analysis.slices?.findLast((candidate) => candidate.start <= time);
  const segment = analysis.segments.findLast((candidate) => candidate.start <= time);
  return slice?.measure ?? segment?.measure ?? "";
}
