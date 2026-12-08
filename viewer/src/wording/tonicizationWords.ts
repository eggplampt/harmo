import type { TonicizationReading } from "../analysisDocument";
import { keyWords } from "./keyWords";

/** What the wording needs of a tonicization: the two keys, and the degree that names it. */
export type Turn = Pick<TonicizationReading, "home" | "key" | "degree">;

/** Says in plain words what a tonicization is, for a reader who has not met the term. */
export const TONICIZATION_MEANING =
  "A tonicization is a brief turn toward another key. For a moment a chord other than the tonic is treated as if it were a tonic, most often by sounding its own dominant before it. Then the music carries on in the key it was in. The key does not change, so the Key lane draws the turn inside the band of the key around it.";

/** Says how a tonicization differs from a modulation, and that the line between them is not sharp. */
export const MODULATION_DIFFERENCE =
  "A modulation is a change of key: a cadence confirms the new key and the music goes on in it. A tonicization is short, no cadence confirms it, and the old key comes straight back. The textbooks draw no sharp line between the two and say that listeners differ, so a turn shown here as a tonicization may also be heard as a short modulation.";

/** Writes the short label of a tonicization: an arrow to the degree it turns toward. */
export function turnLabel(turn: Turn): string {
  return `→ ${turn.degree}`;
}

/** Writes the fuller label, which also names the key turned toward. */
export function turnLongLabel(turn: Turn): string {
  return `→ ${turn.degree} (${keyWords(turn.key)})`;
}

/** Names a tonicization as a title: "Tonicization of V in C major". */
export function turnTitle(turn: Turn): string {
  return `Tonicization of ${turn.degree} in ${keyWords(turn.home)}`;
}

/** Says what the box of a tonicization shows, for its hint. */
export function turnHint(turn: Turn): string {
  return `${turnTitle(turn)}: a brief turn toward ${keyWords(turn.key)}, within ${keyWords(turn.home)}.`;
}

/** Says what the box of a tonicization shows when the final reading does not keep it. */
export function turnRevisedHint(turn: Turn): string {
  return `${turnHint(turn)} Heard so at the time, revised later.`;
}

/** Says how the reading writes a tonicization and why it lies within the key around it. */
export function turnStatusSentence(turn: TonicizationReading): string {
  const [home, key] = [keyWords(turn.home), keyWords(turn.key)];
  const toward = `turns toward ${key}, the key of ${turn.degree} in ${home}`;
  if (turn.notation === "applied_chords")
    return `This stretch ${toward}. The reading stays in ${home} and writes these chords in relation to ${key}.`;
  return `This stretch ${toward}. The reading writes its chords in ${key}, but it comes from ${home}, goes straight back to ${home} and does not confirm ${key} on the way, so the stretch lies within ${home}.`;
}

/** Says when the listener first heard a tonicization, given the place in words, if the document says. */
export function turnHeardSentence(turn: TonicizationReading, place: string | undefined): string {
  if (!place) return "The analysis does not say when the listener first heard it so.";
  const home = keyWords(turn.home);
  if (turn.notation === "applied_chords")
    return `The listener first heard this turn within ${home} at ${place}.`;
  return `The listener first heard this turn as lying within ${home} at ${place}, once the music had come back to ${home}. Until then it could have been the start of a change of key to ${keyWords(turn.key)}.`;
}

/** Says how long the listener heard a tonicization that the final reading does not keep. */
export function turnHeldSentence(from: string, until: string | undefined): string {
  const lasted = until ? `from ${from} until ${until}` : `from ${from}`;
  return `Heard as a tonicization at the time, revised later. The listener heard it so ${lasted}.`;
}

/** Says that a chord of the final reading belongs to a tonicization. */
export function turnMemberSentence(turn: Turn): string {
  return `This chord belongs to a tonicization of ${turn.degree} in ${keyWords(turn.home)}: a brief turn toward ${keyWords(turn.key)} that does not change the key.`;
}

/** Says what the box of a tonicization in an expert lane shows, ending with whose analysis it is. */
export function expertTurnHint(turn: Turn, isKeyArea: boolean, source: string): string {
  const [home, key] = [keyWords(turn.home), keyWords(turn.key)];
  if (!isKeyArea)
    return `${turnTitle(turn)}, ${source}: these chords are written in relation to ${key}.`;
  return `${turnTitle(turn)}: the labels are in ${key} here, ${source}, between two stretches in ${home} and with nothing that confirms ${key}.`;
}
