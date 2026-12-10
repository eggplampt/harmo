import type { ChordOffer } from "../analysisDocument";
import { chordSymbol } from "./chordSymbol";
import { readingInKey } from "./readingWords";

/** Says in plain words how the figure heard at the beat is read, for a reader who has not met the term. */
export const BEAT_FIGURE_MEANING =
  "A harmony often stays while its lowest note changes or a seventh joins it for a beat. The figure heard at the beat is the chord as it sounds at that beat: its bass is the lowest note of the harmony sounding when the beat begins, and it has a seventh if one sounds during the beat. It is offered beside the readings so that the chord as it sounds is always among them.";

/** Says in plain words why the dominant can be named two ways, for a reader who has not met the term. */
export const ROOTLESS_MEANING =
  "The leading-tone triad, such as B–D–F in C major, holds every note of the dominant seventh G–B–D–F except its root, and it is often heard as that seventh chord without its root. Where the root of the dominant does not sound, either name fits the notes, so the one the readings do not give is offered beside them.";

/** Says in plain words why the supertonic is offered over the subdominant's bass, for a reader who has not met the term. */
export const SUBDOMINANT_SIXTH_MEANING =
  "Over the same bass, the subdominant and the supertonic with its third in the bass share two notes and differ in one: in C major, IV is F–A–C, and ii6 is D–F–A with F in the bass, the D sounding where IV would have C. Where the note a sixth above the bass sounds and the fifth does not, the chord can be heard as the supertonic over the subdominant's bass, so it is offered beside the subdominant. In minor the same note gives the diminished supertonic, or, lowered, the Neapolitan sixth.";

/** Says in plain words why a seventh chord is also offered as its triad. */
export const WITHOUT_SEVENTH_MEANING =
  "A seventh that sounds for only part of a chord may be heard as a member of the chord or as a note outside it that passes through. Where the seventh does not sound, the triad alone fits the notes, so it is offered beside the seventh chord.";

/** Says in plain words why a chord is also offered over the other note of an arpeggiated bass. */
export const ARPEGGIATED_BASS_MEANING =
  "Where the bass leaps back and forth between the root and the third of a chord, either note may be heard as its real bass, so the chord is offered both in root position and with its third in the bass.";

/** Says in plain words why a chord is also offered over the bass sounding at the moment. */
export const BASS_AT_MOMENT_MEANING =
  "A chord's position is decided by the note in the bass. Where the lowest note of a beat so far is another note of the chord than the one its reading takes as the bass, the chord can be heard over that note at this moment, so it is offered in that position too, with its seventh only if the seventh sounds then.";

/** Tags a chord or reading offered over the bass sounding at the moment. */
export const BASS_AT_MOMENT_TAG = "over the bass sounding now";

/** Says how a chord or reading offered over the bass sounding at the moment relates to the harmony it is heard in. */
export const BASS_AT_MOMENT_WORDS = "over the bass it has reached at this moment";

/** Tags a reading offered as the other chord that holds the two notes sounding over its bass. */
export const DYAD_TRIAD_TAG = "the other chord of these two notes";

/** Says how a reading offered as the other chord of the two notes sounding relates to the reading ranked first. */
export const DYAD_TRIAD_WORDS =
  "the other chord of the key that holds the only two notes sounding over this bass";

/** Returns the heading and the paragraph that say what an offered figure is. */
export function figureMeaning(chord: ChordOffer): [string, string] {
  if (chord.rootless) return ["Why the dominant has two names here", ROOTLESS_MEANING];
  if (chord.subdominant_sixth)
    return ["Why the supertonic is offered over this bass", SUBDOMINANT_SIXTH_MEANING];
  if (chord.without_seventh)
    return ["Why the chord is offered without its seventh", WITHOUT_SEVENTH_MEANING];
  if (chord.arpeggiated_bass)
    return ["Why the chord is offered over another bass", ARPEGGIATED_BASS_MEANING];
  if (chord.bass_at_moment)
    return ["Why the chord is offered over the bass sounding now", BASS_AT_MOMENT_MEANING];
  return ["What the figure heard at the beat is", BEAT_FIGURE_MEANING];
}

/** Says what the box of a figure heard at the beat shows, for its hint. */
export function beatFigureHint(chord: ChordOffer): string {
  const heard = chord.heard_as ?? chord.held_by;
  if (chord.rootless) {
    return `${readingInKey(heard)}: ${readingInKey(chord.held_by)} named the other way, since the root of the dominant does not sound now`;
  }
  if (chord.subdominant_sixth) {
    return `${readingInKey(heard)}: the sixth above the bass of ${readingInKey(chord.held_by)} sounds now in place of its fifth`;
  }
  if (chord.arpeggiated_bass) {
    return `${readingInKey(heard)}: ${readingInKey(chord.held_by)} over the other note of its arpeggiated bass`;
  }
  if (chord.bass_at_moment) {
    return `${readingInKey(heard)}: ${readingInKey(chord.held_by)} ${BASS_AT_MOMENT_WORDS}`;
  }
  if (chord.without_seventh) {
    return `${readingInKey(heard)}: ${readingInKey(chord.held_by)} without its seventh, which does not sound now`;
  }
  return `${readingInKey(heard)}: the figure heard at this beat inside ${readingInKey(chord.held_by)}, from the bass note and the seventh sounding now`;
}

/** Says how a figure heard at the beat relates to the reading that holds its harmony. */
export function beatFigureSentence(chord: ChordOffer): string {
  const heard = chord.heard_as ?? chord.held_by;
  const held = readingInKey(chord.held_by);
  if (chord.arpeggiated_bass) {
    return `The listener hears the chord here as ${held}. Its bass leaps between the root and the third, and either may be heard as the real bass, so the same harmony is also ${heard.figure} (${chordSymbol(heard)}). None of the readings the listener keeps in mind writes the chord this way, so it is offered beside them.`;
  }
  if (chord.bass_at_moment) {
    return `The listener hears the chord here as ${held}. The lowest note of this beat so far is another note of the chord, and heard over that bass at this moment the same harmony is ${heard.figure} (${chordSymbol(heard)}). None of the readings the listener keeps in mind writes the chord this way, so it is offered beside them.`;
  }
  if (chord.without_seventh) {
    return `The listener hears the chord here as ${held}. Its seventh does not sound here, and a seventh that sounds for only part of a chord may be heard as a note outside it, so the same harmony is also ${heard.figure} (${chordSymbol(heard)}). None of the readings the listener keeps in mind writes the chord this way, so it is offered beside them.`;
  }
  if (chord.subdominant_sixth) {
    return `The listener hears the chord here as ${held}. Its fifth does not sound here, and the note a sixth above its bass does, so the same bass and third with that note are also ${heard.figure} (${chordSymbol(heard)}). None of the readings the listener keeps in mind writes the chord this way, so it is offered beside them.`;
  }
  if (chord.rootless) {
    return `The listener hears the chord here as ${held}. The root of the dominant does not sound here, and the leading-tone triad holds the notes of the dominant seventh without its root, so the same notes are also ${heard.figure} (${chordSymbol(heard)}). None of the readings the listener keeps in mind writes the chord this way, so it is offered beside them.`;
  }
  return `This is the figure heard at this beat. The listener hears the harmony here as ${held}. With the bass note and the seventh that sound at this beat, the same harmony is ${heard.figure} (${chordSymbol(heard)}). None of the readings the listener keeps in mind writes the chord this way, so it is offered beside them.`;
}
