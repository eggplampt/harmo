const LETTERS = "CDEFGAB";
const NATURAL_SEMITONES = [0, 2, 4, 5, 7, 9, 11];

/**
 * Keeps, of the notes found outside a key's major or natural minor scale, those that lie outside the key:
 * in a minor key, the raised sixth and seventh degrees, as of the melodic and harmonic minor, belong to it.
 * Keys are named with a capital for major and a small letter for minor: "D", "b", "f#".
 */
export function notesOutsideKey(outside: string[], key: string): string[] {
  const isMinor = key.charAt(0) !== key.charAt(0).toUpperCase();
  if (!isMinor) return outside;
  return outside.filter((note) => !isRaisedSixthOrSeventh(note, key));
}

function isRaisedSixthOrSeventh(note: string, key: string): boolean {
  const steps = (letterIndex(note) - letterIndex(key) + 7) % 7;
  const semitones = (semitonesOf(note) - semitonesOf(key) + 12) % 12;
  return (steps === 5 && semitones === 9) || (steps === 6 && semitones === 11);
}

function letterIndex(name: string): number {
  return LETTERS.indexOf(name.charAt(0).toUpperCase());
}

/** The pitch class of a note or key name: its letter and then its sharps (#) and flats (b). */
function semitonesOf(name: string): number {
  const accidentals = name.slice(1);
  const sharps = accidentals.split("#").length - 1;
  const flats = accidentals.split("b").length - 1;
  return NATURAL_SEMITONES[letterIndex(name)]! + sharps - flats;
}
