import type { AnalysisDocument, PhraseEnding } from "../analysisDocument";
import { phraseFavourWords } from "../wording/phraseFavourWords";
import { chordEndAt } from "./chordEndAt";
import type { Lane, LaneBox } from "./lane";
import { placeLabel } from "./placeLabel";

/** Builds the phrase lane: a bracket per phrase, from the ending before it to its own. */
export function phraseLane(document: AnalysisDocument): Lane {
  const endings = document.phrases.top;
  const ends = endings.map((ending) => chordEndAt(document, ending.time));
  const start = document.segments[0]?.start ?? 0;
  const boxes = endings.map((ending, index) =>
    phraseBox(ending, index, [ends[index - 1] ?? start, ends[index]!]),
  );
  return { id: "phrases", name: "Phrases", rows: [boxes] };
}

function phraseBox(ending: PhraseEnding, index: number, [start, end]: [number, number]): LaneBox {
  const uncertain = ending.status === "Interpretive";
  const favour = phraseFavourWords(ending);
  const status = uncertain ? ", open to interpretation" : "";
  return {
    start,
    end,
    label: `ends: ${favour}`,
    hint: `Phrase ending at ${placeLabel(ending)}, favoured by ${favour}${status}`,
    uncertain,
    texture: "plain",
    mark: ending.time,
    selection: { kind: "phrase", phrase: index },
  };
}
