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

/** Says where a note sounds in the texture: "in the melody", "in the bass", or nothing. */
export function voiceWords(note: FoundNote, lowest: boolean): string {
  if (note.melody) return " in the melody";
  return lowest ? " in the bass" : "";
}
