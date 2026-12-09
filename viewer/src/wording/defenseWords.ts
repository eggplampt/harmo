/**
 * Says why a label that is neither the expert's nor written differently from it is defensible, or what differs in it
 * where no rule accounts for the difference, keyed by the id that `Kind::id` in src/bench/practical.rs gives.
 */
const DEFENSE_WORDS: Record<string, string> = {
  "same-chord":
    "it names the expert's chord in the expert's key under another Roman numeral, as V/IV against I",
  "key-placement":
    "it names the expert's chord in a key that the expert changes to or from nearby, so that the two place the change of key at different chords",
  "key-tonicization":
    "it names the expert's chord in a key that one of the two hears as a brief turn (a tonicization) and the other as a change of key",
  "key-parallel": "it names the expert's chord in the other mode of the expert's key",
  "key-related":
    "it names the expert's chord in the relative key of the expert's, or in the same key spelled another way",
  "chord-bass": "it names the expert's chord over another bass, the lowest note sounding",
  "chord-seventh": "it names the expert's chord with or without its seventh, as the notes allow",
  "chord-dominant":
    "one names the dominant chord V and the other the leading-tone chord vii°, which do the same job",
  "chord-fit":
    "it names another chord that fits the notes sounding at least as well as the expert's",
  "key-and-chord": "its key and its chord each differ in a way that the sources leave open",
  "unexplained-key": "the key differs in a way that no rule accounts for",
  "unexplained-chord": "the chord differs in a way that no rule accounts for",
  "unexplained-key-and-chord": "both the key and the chord differ",
  unread: "harmo gives no reading here",
};

/** Says why a label is defensible, or what differs in an unexplained one, given the id of its verdict's reason. */
export function defenseWords(reason: string): string {
  return DEFENSE_WORDS[reason] ?? "no rule accounts for the difference";
}
