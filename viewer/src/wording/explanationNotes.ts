import type { FoundNote } from "../analysisDocument";
import { listWords } from "./grammar";
import type { ExplanationInput } from "./explanationTypes";

/** Writes a note name with true sharp and flat signs: "F♯5", "B♭". */
export function noteWords(name: string): string {
  return name.charAt(0) + name.slice(1).replaceAll("#", "♯").replaceAll("b", "♭");
}

/** Drops the octave from a note name: "F#5" to "F#". */
export function pitchName(name: string): string {
  return name.replace(/-?\d+$/, "");
}

/** Keeps one of each note, by its pitch, part and onset, in order of onset and then of pitch. */
export function distinctNotes(notes: FoundNote[]): FoundNote[] {
  const seen = new Map<string, FoundNote>();
  for (const note of notes) seen.set(`${note.midi} ${note.part} ${note.onset}`, note);
  return [...seen.values()].sort((a, b) => a.onset - b.onset || a.midi - b.midi);
}

/** Writes a beat number with at most two decimals. */
function beatNumber(beat: number): string {
  return String(Math.round(beat * 100) / 100);
}

/** Names the places of a set of onsets: "beat 3", "beats 3 and 4", or "m. 15, beat 3" when asked for the measure. */
export function onsetsWords(
  input: ExplanationInput,
  onsets: number[],
  withMeasure = false,
): string {
  const places = [...new Set(onsets)].sort((a, b) => a - b).map((time) => input.beatOf(time));
  if (places.some((place) => place === undefined)) return "";
  const known = places as { measure: string; beat: number }[];
  const measures = [...new Set(known.map((place) => place.measure))];
  const beats = listWords(known.map((place) => beatNumber(place.beat)));
  const beatWord = known.length > 1 ? "beats" : "beat";
  if (measures.length > 1)
    return listWords(known.map((p) => `m. ${p.measure}, beat ${beatNumber(p.beat)}`));
  return withMeasure ? `m. ${measures[0]}, ${beatWord} ${beats}` : `${beatWord} ${beats}`;
}

/** Names the pitch classes of some notes once each, in order of first onset: "B and C". */
export function pitchesWords(notes: FoundNote[]): string {
  const names = [...new Set(distinctNotes(notes).map((note) => noteWords(pitchName(note.name))))];
  return listWords(names);
}

/** Names some notes of one pitch with their places: "the C on beats 3 and 4". */
export function notesAtWords(input: ExplanationInput, notes: FoundNote[]): string {
  const distinct = distinctNotes(notes);
  const pitch = pitchesWords(distinct);
  const where = onsetsWords(
    input,
    distinct.map((note) => note.onset),
  );
  return where ? `the ${pitch} on ${where}` : `the ${pitch}`;
}

/**
 * Says where some notes are struck, as a teacher would, with its preposition: "on beat 2", "on beats 2 and 4",
 * "on the off-beat after beat 2", "on the off-beats after beats 2 and 3", or "in beat 2" for other fractions.
 */
export function atWords(input: ExplanationInput, onsets: number[]): string {
  const places = [...new Set(onsets)].sort((a, b) => a - b).map((time) => input.beatOf(time));
  if (places.some((place) => place === undefined)) return "";
  const known = places as { measure: string; beat: number }[];
  if (new Set(known.map((place) => place.measure)).size > 1)
    return `at ${listWords(known.map((p) => `m. ${p.measure}, beat ${beatNumber(p.beat)}`))}`;
  const fraction = (beat: number) => Math.round((beat % 1) * 100) / 100;
  const kinds = new Set(known.map((place) => fraction(place.beat)));
  const whole = known.map((place) => String(Math.floor(place.beat)));
  const beats = (count: number) => (count > 1 ? "beats" : "beat");
  if (kinds.size === 1 && kinds.has(0)) return `on ${beats(whole.length)} ${listWords(whole)}`;
  if (kinds.size === 1 && kinds.has(0.5))
    return `on the off-beat${whole.length > 1 ? "s" : ""} after ${beats(whole.length)} ${listWords(whole)}`;
  return listWords(
    known.map((place) => {
      const part = fraction(place.beat);
      const beat = Math.floor(place.beat);
      if (part === 0) return `on beat ${beat}`;
      return part === 0.5 ? `on the off-beat after beat ${beat}` : `in beat ${beat}`;
    }),
  );
}

/** Says where a note sounds in the texture: "in the melody", "in the bass", or nothing. */
export function voiceWords(note: FoundNote, lowest: boolean): string {
  if (note.melody) return " in the melody";
  return lowest ? " in the bass" : "";
}

const FIGURES: [RegExp, string][] = [
  [/64$/, "⁶₄"],
  [/65$/, "⁶₅"],
  [/43$/, "⁴₃"],
  [/42$/, "⁴₂"],
  [/2$/, "⁴₂"],
  [/6$/, "⁶"],
  [/7$/, "⁷"],
];

/** Writes a Roman numeral with its figures set as a theory text sets them: "V64/V" as "V⁶₄/V", "viio7" as "vii°⁷". */
export function figureWords(figure: string): string {
  return figure
    .split("/")
    .map((part, index) => {
      if (index > 0) return part.replace(/o/g, "°").replace(/ø/g, "ø");
      const numeral = part.replace(/o(?=\d|$)/, "°");
      const found = FIGURES.find(([pattern]) => pattern.test(numeral));
      return found ? numeral.replace(found[0], found[1]) : numeral;
    })
    .join("/");
}

/** Names a reading by its figure and key: "V⁶₄ in G". */
export function readingName(reading: { figure: string; key: string }): string {
  return `${figureWords(reading.figure)} in ${reading.key}`;
}

/** Says how much of a whole a part is, in words: "less than a quarter", "at least half". */
export function shareWords(part: number, whole: number): string {
  const share = whole > 0 ? part / whole : 0;
  if (share >= 0.5) return share >= 0.99 ? "the whole" : "at least half";
  if (share < 0.25) return "less than a quarter";
  if (share < 1 / 3) return "less than a third";
  return "less than half";
}

/** Puts "a" or "an" before words that begin with a note letter: "an E major triad". */
export function articled(words: string): string {
  return /^[AEF]/.test(words) ? `an ${words}` : `a ${words}`;
}
