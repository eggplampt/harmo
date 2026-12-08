import type { AnalysisDocument, PhraseEnding, Place } from "../analysisDocument";
import { phraseFavourWords } from "../wording/phraseFavourWords";
import { chordEndAt } from "./chordEndAt";
import { type Heard, heardUntil } from "./heard";
import type { Lane, LaneBox } from "./lane";
import { placeLabel } from "./placeLabel";

/**
 * Builds the phrase lane: a bracket per phrase, from the ending before it to its own,
 * and in a second row a trace of each ending that was heard at the time and given up.
 * The document has no phrase endings by moment, so the listener at a moment
 * is shown the final endings heard so far.
 */
export function phraseLane(document: AnalysisDocument, heard: Heard): Lane {
  const until = heardUntil(heard);
  const endings = document.phrases.top;
  const foundLater = new Set(document.phrases.only_in_top.map((place) => place.slice));
  const ends = endings.map((ending) => chordEndAt(document, ending.time));
  const start = document.segments[0]?.start ?? 0;
  const boxes = endings.map((ending, index) => {
    const range: [number, number] = [ends[index - 1] ?? start, ends[index]!];
    return phraseBox(ending, index, range, foundLater.has(ending.slice));
  });
  const ghosts = document.phrases.only_held_at_moment.map((place) => ghostBox(document, place));
  const heardSoFar = (box: LaneBox) => (box.mark ?? box.start) < until;
  return {
    id: "phrases",
    name: "Phrases",
    rows: [boxes.filter(heardSoFar), ghosts.filter(heardSoFar)],
  };
}

function phraseBox(
  ending: PhraseEnding,
  index: number,
  [start, end]: [number, number],
  foundLater: boolean,
): LaneBox {
  const uncertain = ending.status === "Interpretive";
  const favour = phraseFavourWords(ending);
  const status = uncertain ? ", open to interpretation" : "";
  const later = foundLater ? ". Not heard as an ending at the time, found later" : "";
  return {
    start,
    end,
    label: `ends: ${favour}`,
    hint: `Phrase ending at ${placeLabel(ending)}, favoured by ${favour}${status}${later}`,
    uncertain,
    texture: "plain",
    mark: ending.time,
    selection: { kind: "phrase", phrase: index },
  };
}

function ghostBox(document: AnalysisDocument, place: Place): LaneBox {
  return {
    start: place.time,
    end: chordEndAt(document, place.time),
    label: "(end)",
    longLabel: "ending heard then, revised",
    hint: `${placeLabel(place)}: heard as a phrase ending at the time, revised later`,
    uncertain: false,
    texture: "dashed",
    mark: place.time,
    ghost: true,
  };
}
