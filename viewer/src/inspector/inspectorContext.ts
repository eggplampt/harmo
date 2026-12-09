import type { AnalysisDocument } from "../analysisDocument";
import type { Catalog } from "../catalog";
import type { Heard } from "../lanes/heard";
import type { Listening } from "../listening/listening";
import type { Selection } from "../selection";
import type { TimedPlace } from "../wording/placeWords";

/** What the inspector's sections need from the viewer. */
export interface InspectorContext {
  document: AnalysisDocument;
  catalog: Catalog;
  /** What the listener held as the piece went on, when the document says. */
  listening?: Listening;
  /** The point of view of the lanes: the listener at the playhead, or undefined for the reading ranked first at the end. */
  heard(): Heard;
  /** Names a place in words, such as "m. 14, beat 3". */
  place(place: TimedPlace): string;
  /** Gives the measure number and beat of a time, when the score's outline is known. */
  beatOf?(time: number): { measure: string; beat: number } | undefined;
  select(selection: Selection): void;
}
