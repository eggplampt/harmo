/**
 * Says how a label written differently from the expert's differs from it, keyed by the name of the equivalence, the
 * convention by which the two say the same thing. `Credit` in src/bench/equivalence.rs defines each equivalence.
 */
const CREDIT_WORDS: Record<string, string> = {
  seventh:
    "they differ only in whether they name the chord's seventh, which sounds for only part of the chord",
  inversion: "they name the same chord with a different note of it in the bass, as the bass moves",
  applied:
    "one writes the chord relative to another key it turns toward, as V/V or I/V in C, and the other writes it in that key, as V in G, or, for a chord of the key itself, as V in C",
  tonicization:
    "one hears a brief turn toward another key (a tonicization), and the other a short change into it (a modulation)",
  rootless:
    "one names a dominant seventh chord whose root is silent, and the other the leading-tone chord that its sounding notes form",
  pedal: "they differ only in how they name the chords above a held bass note (a pedal)",
  bass: "they name the same chord with different bass notes, since the lowest note changes while the chord lasts",
  arpeggio:
    "they name the same chord with its root or its third in the bass, while the bass moves between the two",
  detail: "one names a brief passing or neighbouring chord, and the other only the chord around it",
  "six-four":
    "one names a cadential six-four, which decorates the dominant, as I64 and the other as V",
  dominant:
    "one names the dominant chord V and the other the leading-tone chord vii°, which do the same job",
  timing: "harmo gives the expert's label within an eighth note of where the expert places it",
};

/** Says how a label written differently from the expert's differs from it, given the name of the equivalence. */
export function creditWords(credit: string): string {
  return CREDIT_WORDS[credit] ?? "they differ only in how they are written";
}
