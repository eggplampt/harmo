import type { AnalysisDocument, HeldPlace, PhraseEnding, Place } from "../analysisDocument";
import {
  type IndexedHeldEnding,
  endingsGivenUp,
  endingsHeldAt,
  finalEndingAt,
  heldBetween,
} from "../listening/heldPhrases";
import { phraseFavourSentence, phraseFavourWords } from "../wording/phraseFavourWords";
import { chordEndAt } from "./chordEndAt";
import { type Heard, heardUntil } from "./heard";
import type { Lane, LaneBox } from "./lane";
import { placeLabel } from "./placeLabel";

const LANE = { id: "phrases", name: "Phrases" } as const;

/**
 * Builds the phrase lane: a bracket per phrase, from the ending before it to its own.
 * For the final reading a second row holds a trace of each ending that was held at some moment and given up.
 * For the listener at a moment the brackets are those of the division held then,
 * followed by the phrase that has not ended yet.
 * A document that does not say what was held shows the listener the final endings heard so far.
 */
export function phraseLane(document: AnalysisDocument, heard: Heard): Lane {
  if (heard && document.phrases.held) return { ...LANE, rows: [heldBoxes(document, heard), []] };
  const until = heardUntil(heard);
  const heardSoFar = (box: LaneBox) => (box.mark ?? box.start) < until;
  const rows = [finalBoxes(document), ghostBoxes(document)];
  return { ...LANE, rows: rows.map((row) => row.filter(heardSoFar)) };
}

function finalBoxes(document: AnalysisDocument): LaneBox[] {
  const endings = document.phrases.top;
  const foundLater = new Set(document.phrases.only_in_top.map((place) => place.slice));
  return bracketsOf(document, endings, (ending, index, range) =>
    phraseBox(ending, index, range, foundLater.has(ending.slice)),
  );
}

/** Builds one bracket per ending, each from the end of the chord that the ending before arrives on. */
function bracketsOf<Ending extends Place>(
  document: AnalysisDocument,
  endings: Ending[],
  box: (ending: Ending, index: number, range: [number, number]) => LaneBox,
): LaneBox[] {
  const ends = endings.map((ending) => chordEndAt(document, ending.time));
  const start = document.segments[0]?.start ?? 0;
  return endings.map((ending, index) =>
    box(ending, index, [ends[index - 1] ?? start, ends[index]!]),
  );
}

function heldBoxes(document: AnalysisDocument, heard: NonNullable<Heard>): LaneBox[] {
  const held = endingsHeldAt(document, heard.slice);
  const brackets = bracketsOf(
    document,
    held.map(({ ending }) => ending),
    (_, index, range) => heldBox(document, heard, held[index]!, range),
  );
  const openFrom = brackets.at(-1)?.end ?? document.segments[0]?.start ?? 0;
  const until = heardUntil(heard);
  return openFrom < until ? [...brackets, openBox(openFrom, until)] : brackets;
}

/** Builds the bracket of an ending held at a moment: the final reading's when it keeps the ending. */
function heldBox(
  document: AnalysisDocument,
  heard: NonNullable<Heard>,
  { ending, index }: IndexedHeldEnding,
  range: [number, number],
): LaneBox {
  const final = finalEndingAt(document, ending);
  if (final >= 0) return phraseBox(document.phrases.top[final]!, final, range, false);
  const after = heard.listening.slices[heldBetween(ending)[1] + 1];
  const when = after ? `Revised at m. ${after.measure}` : "Revised";
  return {
    start: range[0],
    end: range[1],
    label: "ends here",
    hint: `Phrase ending heard at ${placeLabel(ending)}. ${when}: the final reading has no phrase ending here.`,
    uncertain: false,
    texture: "dashed",
    revised: true,
    mark: ending.time,
    selection: { kind: "heldPhrase", phrase: index },
  };
}

/** Builds the bracket of the phrase that has not ended by the moment, which stays open on the right. */
function openBox(start: number, end: number): LaneBox {
  return {
    start,
    end,
    label: "",
    hint: "This phrase has not ended yet",
    uncertain: false,
    texture: "plain",
    open: true,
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
  const status = uncertain ? " It is open to interpretation." : "";
  const later = foundLater ? " It was not heard as a phrase ending at the time, only later." : "";
  return {
    start,
    end,
    label: `ends: ${favour}`,
    hint: `Phrase ending at ${placeLabel(ending)}. ${phraseFavourSentence(ending)}${status}${later}`,
    uncertain,
    texture: "plain",
    mark: ending.time,
    selection: { kind: "phrase", phrase: index },
  };
}

/** Builds the traces of the endings given up: those held at some moment, or those the document lists as revised. */
function ghostBoxes(document: AnalysisDocument): LaneBox[] {
  const givenUp: Place[] = document.phrases.held
    ? endingsGivenUp(document).map(({ ending }) => ending)
    : document.phrases.only_held_at_moment;
  return givenUp.map((place) => ghostBox(document, place));
}

function ghostBox(document: AnalysisDocument, place: Place | HeldPlace): LaneBox {
  return {
    start: place.time,
    end: chordEndAt(document, place.time),
    label: "(end)",
    longLabel: "ending heard then, revised",
    hint: `Phrase ending at ${placeLabel(place)}: heard as an ending at the time, revised later.`,
    uncertain: false,
    texture: "dashed",
    mark: place.time,
    ghost: true,
  };
}
