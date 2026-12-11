/**
 * Says how a label differs from the expert's where a relation on the whole label decides its verdict, keyed by the
 * relation's name. `Credit` in src/bench/equivalence.rs defines each relation and says whether it is a difference of
 * notation, an open question, or one that no source accounts for.
 */
const CREDIT_WORDS: Record<string, string> = {
  seventh:
    "they differ only in whether they name the chord's seventh, which sounds for only part of the chord",
  inversion: "they name the same chord with a different note of it in the bass, as the bass moves",
  applied:
    "they write the same chord in two ways that name the same notes, as vii°7/V and vii°7/v, or as I/V and V after V/V in C",
  tonicization:
    "one hears a brief turn toward another key (a tonicization), and the other a short change into it (a modulation)",
  pivot: "they place the same change of key at different chords that belong to both keys",
  rootless:
    "one names a dominant seventh chord whose root is silent, and the other the leading-tone chord that its sounding notes form",
  pedal:
    "they differ only in how they mark the inversions of the chords above a held bass note (a pedal)",
  "pedal-chord":
    "one names each chord above a held bass note (a pedal), and the other only the chord of the held note",
  "held-bass":
    "one names the chord over the held bass note and the other in root position, though the bass belongs to every chord above it",
  bass: "they name the same chord with different bass notes, since the lowest note changes while the chord lasts",
  arpeggio:
    "they name the same chord with its root or its third in the bass, while the bass moves between the two",
  detail:
    "one names a brief passing or neighbouring chord, whose bass moves by step or stays, and the other only the chord around it",
  "six-four":
    "one names a cadential six-four, which decorates the dominant, as I64 and the other as V",
  dominant:
    "one names the dominant chord V and the other the leading-tone chord vii°, which share most of their notes and their job",
  timing: "harmo gives the expert's label within an eighth note of where the expert places it",
};

/** Says how a label differs from the expert's, given the name of the relation, or `undefined` for another reason. */
export function creditWords(credit: string): string | undefined {
  return CREDIT_WORDS[credit];
}
