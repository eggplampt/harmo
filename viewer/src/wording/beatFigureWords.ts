import type { ChordOffer } from "../analysisDocument";
import { chordSymbol } from "./chordSymbol";
import { readingInKey } from "./readingWords";

/** Says in plain words how the figure heard at the beat is read, for a reader who has not met the term. */
export const BEAT_FIGURE_MEANING =
  "A harmony often stays while its lowest note changes or a seventh joins it for a beat. The figure heard at the beat is the chord as it sounds at that beat: its bass is the lowest note of the harmony sounding when the beat begins, and it has a seventh if one sounds during the beat. It is offered beside the readings so that the chord as it sounds is always among them.";

/** Says what the box of a figure heard at the beat shows, for its hint. */
export function beatFigureHint(chord: ChordOffer): string {
  const heard = chord.heard_as ?? chord.held_by;
  return `${readingInKey(heard)}: the figure heard at this beat inside ${readingInKey(chord.held_by)}, from the bass note and the seventh sounding now`;
}

/** Says how a figure heard at the beat relates to the reading that holds its harmony. */
export function beatFigureSentence(chord: ChordOffer): string {
  const heard = chord.heard_as ?? chord.held_by;
  const held = readingInKey(chord.held_by);
  return `This is the figure heard at this beat. The listener hears the harmony here as ${held}. With the bass note and the seventh that sound at this beat, the same harmony is ${heard.figure} (${chordSymbol(heard)}). None of the readings the listener keeps in mind writes the chord this way, so it is offered beside them.`;
}
