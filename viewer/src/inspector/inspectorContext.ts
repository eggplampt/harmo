import type { AnalysisDocument } from "../analysisDocument";
import type { Catalog } from "../catalog";
import type { Listening } from "../listening/listening";
import type { Selection } from "../selection";
import type { TimedPlace } from "../wording/placeWords";

/** What the inspector's sections need from the viewer. */
export interface InspectorContext {
  document: AnalysisDocument;
  catalog: Catalog;
  /** What the listener held as the piece went on, when the document says. */
  listening?: Listening;
  /** Names a place in words, such as "m. 14, beat 3". */
  place(place: TimedPlace): string;
  select(selection: Selection): void;
}
