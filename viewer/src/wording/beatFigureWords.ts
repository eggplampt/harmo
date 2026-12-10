import type { ChordOffer } from "../analysisDocument";
import { chordSymbol } from "./chordSymbol";
import { readingInKey } from "./readingWords";

/** Says in plain words how the figure heard at the beat is read, for a reader who has not met the term. */
export const BEAT_FIGURE_MEANING =
  "A harmony often stays while its lowest note changes or a seventh joins it for a beat. The figure heard at the beat is the chord as it sounds at that beat: its bass is the lowest note of the harmony sounding when the beat begins, and it has a seventh if one sounds during the beat. It is offered beside the readings so that the chord as it sounds is always among them.";

/** Says in plain words why the dominant can be named two ways, for a reader who has not met the term. */
export const ROOTLESS_MEANING =
  "The leading-tone triad, such as B–D–F in C major, holds every note of the dominant seventh G–B–D–F except its root, and it is often heard as that seventh chord without its root. Where the root of the dominant does not sound, either name fits the notes, so the one the readings do not give is offered beside them.";

/** Returns the heading and the paragraph that say what an offered figure is. */
export function figureMeaning(chord: ChordOffer): [string, string] {
  return chord.rootless
    ? ["Why the dominant has two names here", ROOTLESS_MEANING]
    : ["What the figure heard at the beat is", BEAT_FIGURE_MEANING];
}

/** Says what the box of a figure heard at the beat shows, for its hint. */
export function beatFigureHint(chord: ChordOffer): string {
  const heard = chord.heard_as ?? chord.held_by;
  if (chord.rootless) {
    return `${readingInKey(heard)}: ${readingInKey(chord.held_by)} named the other way, since the root of the dominant does not sound now`;
  }
  return `${readingInKey(heard)}: the figure heard at this beat inside ${readingInKey(chord.held_by)}, from the bass note and the seventh sounding now`;
}

/** Says how a figure heard at the beat relates to the reading that holds its harmony. */
export function beatFigureSentence(chord: ChordOffer): string {
  const heard = chord.heard_as ?? chord.held_by;
  const held = readingInKey(chord.held_by);
  if (chord.rootless) {
    return `The listener hears the chord here as ${held}. The root of the dominant does not sound here, and the leading-tone triad holds the notes of the dominant seventh without its root, so the same notes are also ${heard.figure} (${chordSymbol(heard)}). None of the readings the listener keeps in mind writes the chord this way, so it is offered beside them.`;
  }
  return `This is the figure heard at this beat. The listener hears the harmony here as ${held}. With the bass note and the seventh that sound at this beat, the same harmony is ${heard.figure} (${chordSymbol(heard)}). None of the readings the listener keeps in mind writes the chord this way, so it is offered beside them.`;
}
